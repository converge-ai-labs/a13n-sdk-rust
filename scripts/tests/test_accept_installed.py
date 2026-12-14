"""Test the installed SDK's preparation handoff without a live Service."""

import importlib.util
import json
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

import pytest


@pytest.fixture
def accept_installed():
    spec = importlib.util.spec_from_file_location(
        "accept_installed", Path(__file__).resolve().parents[1] / "accept-installed.py"
    )
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_feature_matrix_checks_every_graph_for_preserve_order(accept_installed, tmp_path, monkeypatch):
    trees = []
    leak = False

    def tree(command, **_kwargs):
        flags = tuple(command[command.index("--offline") + 1 :])
        trees.append(flags)
        return 'feature "preserve_order"' if leak and flags == ("--features", "realtime") else ""

    monkeypatch.setattr(accept_installed.subprocess, "check_output", tree)
    accept_installed.check_feature_matrix(tmp_path, {})
    assert trees == [(), ("--no-default-features",), ("--features", "raw"), ("--features", "realtime")]

    leak = True
    with pytest.raises(AssertionError, match="preserve_order"):
        accept_installed.check_feature_matrix(tmp_path, {})


@pytest.mark.parametrize("mode", ["offline", "live", "check-only"])
def test_prepare_checks_examples_and_only_builds_for_execution(accept_installed, tmp_path, monkeypatch, mode):
    package = tmp_path / "package-test" / accept_installed.PACKAGE
    (package / "src").mkdir(parents=True)
    (package / "src/lib.rs").touch()
    binary = tmp_path / "target/debug" / accept_installed.BINARY
    commands = []
    monkeypatch.setattr(accept_installed, "package_from", lambda *_args: package)
    monkeypatch.setattr(accept_installed.subprocess, "run", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(accept_installed, "check_feature_matrix", lambda *_args: commands.append("trees"))

    def compile_artifacts(consumer, extracted, env, *args):
        assert extracted == package
        assert (consumer / "src/bin").is_dir()
        assert env["CARGO_BUILD_BUILD_DIR"] == str(tmp_path / "cache")
        commands.append(args)

    def build(consumer, extracted, env):
        assert extracted == package
        assert (consumer / "src/bin").is_dir() == (mode != "live")
        assert env["CARGO_BUILD_BUILD_DIR"] == str(tmp_path / "cache")
        assert env["CARGO_TARGET_DIR"] == str(tmp_path / "target")
        commands.append("build")
        return binary

    monkeypatch.setattr(accept_installed, "compile_artifacts", compile_artifacts)
    monkeypatch.setattr(accept_installed, "build_binary", build)
    assert accept_installed.prepare(
        tmp_path,
        tmp_path / "archive.crate",
        tmp_path / "cache",
        offline=mode == "offline",
        skip_examples=mode == "live",
        check_only=mode == "check-only",
    ) == (package, None if mode == "check-only" else binary)
    expected = []
    if mode != "live":
        expected.extend(
            [
                "trees",
                (
                    "clippy",
                    "--bins",
                    "--locked",
                    "--offline",
                    "--message-format=json-render-diagnostics",
                    "--",
                    "-D",
                    "warnings",
                    "-D",
                    "clippy::large_enum_variant",
                ),
            ]
        )
    if mode != "check-only":
        expected.append("build")
    assert commands == expected


def test_check_only_packages_but_does_not_run_the_consumer(accept_installed, tmp_path, monkeypatch):
    calls = []
    monkeypatch.setattr(accept_installed, "ROOT", tmp_path)
    monkeypatch.setattr(accept_installed, "cargo", lambda _cwd, _env, *args: calls.append(args[0]))

    def prepare(_directory, _archive, _build_dir, **options):
        assert options == {"offline": False, "skip_examples": False, "check_only": True}
        calls.append("check")
        return tmp_path / "extraction", None

    monkeypatch.setattr(accept_installed, "prepare", prepare)
    monkeypatch.setattr(sys, "argv", ["accept-installed.py", "--check-only"])
    accept_installed.main()
    assert calls == ["package", "check"]


def test_each_extraction_has_its_own_cargo_package_identity(accept_installed, tmp_path):
    archive = tmp_path / "input.crate"
    marker = tmp_path / "lib.rs"
    marker.write_text("// extracted SDK")
    with tarfile.open(archive, "w:gz") as output:
        output.add(marker, arcname=f"{accept_installed.PACKAGE}/src/lib.rs")
    first = accept_installed.package_from(archive, tmp_path)
    second = accept_installed.package_from(archive, tmp_path)
    assert first != second
    assert (first / "src/lib.rs").read_text() == (second / "src/lib.rs").read_text() == marker.read_text()


@pytest.mark.parametrize("check_only", [False, True])
@pytest.mark.parametrize("source, fresh", [("archive", False), ("archive", True), ("checkout", False)])
def test_shared_cargo_cache_cannot_supply_a_stale_or_checkout_sdk(
    accept_installed, tmp_path, monkeypatch, check_only, source, fresh
):
    extracted = tmp_path / "package-independent" / accept_installed.PACKAGE
    final_target = tmp_path / "target"
    env = {"CARGO_BUILD_BUILD_DIR": str(accept_installed.ROOT / "target"), "CARGO_TARGET_DIR": str(final_target)}
    binary = final_target / "debug" / accept_installed.BINARY
    manifest = (extracted if source == "archive" else accept_installed.ROOT) / "Cargo.toml"
    cargo_events = [
        {"reason": "compiler-artifact", "target": {"name": "serde"}, "fresh": True},
        {"reason": "compiler-artifact", "target": {"name": "a13n"}, "fresh": fresh, "manifest_path": str(manifest)},
        {
            "reason": "compiler-artifact",
            "target": {"name": accept_installed.BINARY},
            "executable": None if check_only else str(binary),
        },
    ]
    monkeypatch.setattr(
        accept_installed.subprocess, "check_output", lambda *_args, **_kwargs: "\n".join(map(json.dumps, cargo_events))
    )

    def compile_sdk():
        if check_only:
            return accept_installed.compile_artifacts(tmp_path / "consumer", extracted, env, "clippy")
        return accept_installed.build_binary(tmp_path / "consumer", extracted, env)

    if source == "archive" and not fresh:
        assert compile_sdk() == (None if check_only else binary)
    else:
        with pytest.raises(AssertionError, match="compile a13n from this archive extraction"):
            compile_sdk()


def write_prepared_consumer(accept_installed, directory):
    package = directory / "package-test" / accept_installed.PACKAGE
    (package / "src").mkdir(parents=True)
    (package / "src/lib.rs").touch()
    (package / "Cargo.toml").touch()
    consumer = directory / "consumer"
    consumer.mkdir()
    (consumer / "Cargo.toml").write_text(
        f'[workspace]\n[dependencies]\na13n = {{ path = "{package}", default-features = false }}\n'
    )
    shutil.copyfile(accept_installed.ROOT / "Cargo.lock", consumer / "Cargo.lock")
    binary = directory / "target/debug" / accept_installed.BINARY
    binary.parent.mkdir(parents=True)
    binary.write_bytes(b"prepared executable")
    return package, binary


def test_prepared_acceptance_uses_verified_executable_without_cargo(accept_installed, tmp_path, monkeypatch):
    directory = tmp_path / accept_installed.PREPARED
    package, binary = write_prepared_consumer(accept_installed, directory)
    (directory / accept_installed.OWNER).touch()
    receipt = accept_installed.receipt(directory, package, binary)
    (directory / accept_installed.RECEIPT).write_text(json.dumps(receipt))
    commands = []

    def execute(command, **_kwargs):
        commands.append(command)

    monkeypatch.setattr(accept_installed.subprocess, "run", execute)
    monkeypatch.setattr(sys, "argv", ["accept-installed.py", "--prepared-dir", str(tmp_path), "--offline"])
    accept_installed.main()
    assert commands == [[str(binary), "--offline"]]

    binary.write_bytes(b"a different executable")
    with pytest.raises(AssertionError, match="does not match its build receipt"):
        accept_installed.main()
    assert commands == [[str(binary), "--offline"]]


@pytest.mark.parametrize("symlink", [False, True])
def test_prepare_rejects_overwriting_an_unowned_directory(accept_installed, tmp_path, monkeypatch, symlink):
    child = tmp_path / accept_installed.PREPARED
    if symlink:
        directory = tmp_path / "user-data"
        directory.mkdir()
        child.symlink_to(directory, target_is_directory=True)
        (directory / accept_installed.OWNER).touch()
    else:
        child.mkdir()
    unrelated = child / "data.txt"
    unrelated.write_text("keep me")
    monkeypatch.setattr(
        sys,
        "argv",
        ["accept-installed.py", "--prepare-only", "--prepared-dir", str(tmp_path), "--archive", "unused.crate"],
    )
    with pytest.raises(SystemExit) as error:
        accept_installed.main()
    assert error.value.code == 2
    assert unrelated.read_text() == "keep me"


def test_prepare_replaces_only_managed_files(accept_installed, tmp_path, monkeypatch):
    unrelated = tmp_path / "data.txt"
    unrelated.write_text("keep me")
    directory = tmp_path / accept_installed.PREPARED
    monkeypatch.setattr(
        accept_installed, "prepare", lambda path, *_args, **_kwargs: write_prepared_consumer(accept_installed, path)
    )
    monkeypatch.setattr(
        sys,
        "argv",
        ["accept-installed.py", "--prepare-only", "--prepared-dir", str(tmp_path), "--archive", "unused.crate"],
    )

    accept_installed.main()
    obsolete = directory / "obsolete"
    obsolete.touch()
    accept_installed.main()

    assert unrelated.read_text() == "keep me"
    assert not obsolete.exists()
    assert accept_installed.prepared_binary(directory).is_file()


def test_packaging_failure_invalidates_previous_preparation(accept_installed, tmp_path, monkeypatch):
    unrelated = tmp_path / "data.txt"
    unrelated.write_text("keep me")
    directory = tmp_path / accept_installed.PREPARED
    package, binary = write_prepared_consumer(accept_installed, directory)
    (directory / accept_installed.OWNER).touch()
    (directory / accept_installed.RECEIPT).write_text(json.dumps(accept_installed.receipt(directory, package, binary)))
    assert accept_installed.prepared_binary(directory) == binary

    def fail_package(_cwd, _env, *args):
        assert args[0] == "package"
        assert not directory.exists()
        raise subprocess.CalledProcessError(1, ["cargo", *args])

    monkeypatch.setattr(accept_installed, "cargo", fail_package)
    monkeypatch.setattr(sys, "argv", ["accept-installed.py", "--prepare-only", "--prepared-dir", str(tmp_path)])
    with pytest.raises(subprocess.CalledProcessError):
        accept_installed.main()
    assert not directory.exists()
    assert unrelated.read_text() == "keep me"
    with pytest.raises(FileNotFoundError):
        accept_installed.prepared_binary(directory)
