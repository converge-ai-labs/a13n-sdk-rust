"""Accept the packaged Rust SDK as an independent, extracted-crate consumer.

Run with --check-only for offline package, feature, and Clippy checks, or
--offline to also run the local TCP/serialization checks. Live execution requires
the pinned disposable Service fixture through A13N_* variables.
Use --prepare-only --prepared-dir to compile before starting the fixture, then
--prepared-dir alone to run acceptance without invoking Cargo.
"""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = ROOT / "target/package/a13n-0.0.0.crate"
PACKAGE = "a13n-0.0.0"
BINARY = "a13n-consumer-acceptance"
RECEIPT = "a13n-installed-consumer.json"
PREPARED = ".a13n-prepared"
OWNER = ".a13n-installed-owner"


def packages(lock: Path) -> dict[tuple[str, str], str]:
    data = tomllib.loads(lock.read_text())
    return {
        (package["name"], package["version"]): package.get("checksum", "")
        for package in data["package"]
        if package["name"] not in {"a13n", BINARY}
    }


def cargo(consumer: Path, env: dict[str, str], *args: str) -> None:
    subprocess.run(["cargo", *args], cwd=consumer, env=env, check=True, timeout=480)


def check_feature_matrix(consumer: Path, env: dict[str, str]) -> None:
    for flags in [(), ("--no-default-features",), ("--features", "raw"), ("--features", "realtime")]:
        tree = subprocess.check_output(
            ["cargo", "tree", "-e", "features", "-i", "serde_json", "--locked", "--offline", *flags],
            cwd=consumer,
            env=env,
            text=True,
        )
        if 'feature "preserve_order"' in tree:
            raise AssertionError(f"The SDK enabled serde_json/preserve_order under {flags}:\n{tree}")
    print("Independent consumer feature graphs do not enable serde_json/preserve_order", flush=True)


def package_from(archive_path: Path, directory: Path) -> Path:
    # A new path also gives Cargo a new path-dependency identity when a prepared directory is reused.
    extraction = Path(tempfile.mkdtemp(prefix="package-", dir=directory))
    with tarfile.open(archive_path) as archive:
        for name in archive.getnames():
            parts = PurePosixPath(name).parts
            if not parts or parts[0] != PACKAGE or ".." in parts:
                raise AssertionError(f"Unexpected SDK archive member: {name}")
            if parts[1:2] in {("tmp",), ("a13n-service-cli",)}:
                raise AssertionError("SDK archive contains scratch files or the separate CLI")
        archive.extractall(extraction, filter="data")
    package = extraction / PACKAGE
    if not (package / "src/lib.rs").is_file():
        raise AssertionError("The .crate archive lacks its library source")
    return package


def verify_consumer(consumer: Path, package: Path) -> None:
    manifest = tomllib.loads((consumer / "Cargo.toml").read_text())
    if (
        manifest.get("workspace") != {}
        or manifest["dependencies"]["a13n"] != {"path": str(package), "default-features": False}
        or package.resolve() != package
        or not (package / "src/lib.rs").is_file()
    ):
        raise AssertionError("Consumer must depend only on the extracted crate in an independent workspace")
    source = packages(ROOT / "Cargo.lock")
    for name_version, checksum in packages(consumer / "Cargo.lock").items():
        if name_version not in source or source[name_version] != checksum:
            raise AssertionError(f"Consumer changed SDK dependency resolution: {name_version}")


def write_examples(consumer: Path) -> int:
    examples = consumer / "src/bin"
    examples.mkdir()
    count = 0
    for guide in [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md"))]:
        blocks = re.findall(r"```rust(?:,[^\n]*)?\n(.*?)\n```", guide.read_text(), re.DOTALL)
        for index, block in enumerate(blocks):
            (examples / f"docs_{guide.stem.replace('-', '_')}_{index}.rs").write_text(block + "\n")
            count += 1
    return count


def compile_artifacts(consumer: Path, package: Path, env: dict[str, str], *args: str) -> Path | None:
    output = subprocess.check_output(
        ["cargo", *args],
        cwd=consumer,
        env=env,
        text=True,
        timeout=480,
    )
    compiled_sdk = False
    binary = None
    for line in output.splitlines():
        artifact = json.loads(line)
        if artifact["reason"] != "compiler-artifact":
            continue
        name = artifact["target"]["name"]
        if name == "a13n":
            if Path(artifact["manifest_path"]) != package / "Cargo.toml" or artifact["fresh"]:
                raise AssertionError("Cargo must compile a13n from this archive extraction, not reuse a cached SDK")
            compiled_sdk = True
        elif name == BINARY and artifact.get("executable"):
            binary = Path(artifact["executable"])
    if not compiled_sdk:
        raise AssertionError("Cargo did not compile the extracted SDK")
    print("Cargo compiled the SDK from the fresh archive extraction", flush=True)
    return binary


def build_binary(consumer: Path, package: Path, env: dict[str, str]) -> Path:
    binary = compile_artifacts(
        consumer,
        package,
        env,
        "build",
        "--bin",
        BINARY,
        "--locked",
        "--offline",
        "--message-format=json-render-diagnostics",
    )
    if binary is None or not binary.resolve().is_relative_to(Path(env["CARGO_TARGET_DIR"])):
        raise AssertionError("Cargo did not build the installed-crate acceptance binary in its own target")
    return binary


def prepare(
    directory: Path,
    archive_path: Path,
    build_dir: Path,
    *,
    offline: bool,
    skip_examples: bool,
    check_only: bool = False,
) -> tuple[Path, Path | None]:
    package = package_from(archive_path, directory)
    consumer = directory / "consumer"
    (consumer / "src").mkdir(parents=True)
    shutil.copyfile(ROOT / "scripts/acceptance/main.rs", consumer / "src/main.rs")
    (consumer / "Cargo.toml").write_text(
        f'[package]\nname = "{BINARY}"\nversion = "0.0.0"\n'
        'edition = "2024"\n\n[workspace]\n\n[features]\n'
        'default = ["a13n/default"]\nraw = ["a13n/raw"]\nrealtime = ["a13n/realtime"]\n\n[dependencies]\n'
        f"a13n = {{ path = {json.dumps(str(package), ensure_ascii=False)}, default-features = false }}\n"
        'futures-util = { version = "0.3", default-features = false, features = ["std"] }\n'
        'serde_json = "1"\n'
        'tokio = { version = "1", features = ["macros", "rt-multi-thread", "time", "net", "io-util"] }\n'
    )
    # Only intermediate artifacts are shared; the executable belongs to this exact extraction.
    env = {**os.environ, "CARGO_BUILD_BUILD_DIR": str(build_dir), "CARGO_TARGET_DIR": str(directory / "target")}
    shutil.copyfile(ROOT / "Cargo.lock", consumer / "Cargo.lock")
    subprocess.run(
        ["cargo", "metadata", "--offline", "--format-version", "1"],
        cwd=consumer,
        env=env,
        stdout=subprocess.DEVNULL,
        check=True,
        timeout=480,
    )
    verify_consumer(consumer, package)
    if offline or check_only:
        check_feature_matrix(consumer, env)
    count = None if skip_examples else write_examples(consumer)
    if offline or check_only or count is not None:
        compile_artifacts(
            consumer,
            package,
            env,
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
        )
    if count is not None:
        print(f"Installed crate checked {count} complete documentation examples", flush=True)
    return package, None if check_only else build_binary(consumer, package, env)


def receipt(directory: Path, package: Path, binary: Path) -> dict[str, object]:
    local = binary.relative_to(directory)
    if not binary.resolve().is_relative_to(directory / "target"):
        raise AssertionError("Expected an acceptance binary in the prepared directory's target")
    if package.name != PACKAGE or not package.resolve().is_relative_to(directory):
        raise AssertionError("Expected an extracted crate in the prepared directory")
    relative_package = package.relative_to(directory)
    files = (local, Path("consumer/Cargo.toml"), Path("consumer/Cargo.lock"), relative_package / "Cargo.toml")
    hashes = {}
    for relative in files:
        with (directory / relative).open("rb") as file:
            hashes[relative.as_posix()] = hashlib.file_digest(file, "sha256").hexdigest()
    return {"version": 2, "binary": local.as_posix(), "package": relative_package.as_posix(), "sha256": hashes}


def prepared_binary(directory: Path) -> Path:
    data = json.loads((directory / RECEIPT).read_text())
    binary = directory / data["binary"]
    package = directory / data["package"]
    if data != receipt(directory, package, binary):
        raise AssertionError("Prepared installed-crate consumer does not match its build receipt")
    verify_consumer(directory / "consumer", package)
    return binary


def run_binary(binary: Path, directory: Path, *, offline: bool) -> None:
    subprocess.run(
        [str(binary), *(["--offline"] if offline else [])], cwd=directory / "consumer", check=True, timeout=480
    )
    print("Isolated Rust .crate archive consumer passed", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument(
        "--check-only", action="store_true", help="Check the packaged crate without linking or running it"
    )
    parser.add_argument("--archive", type=Path, help="Use an already packaged SDK instead of running cargo package")
    parser.add_argument(
        "--build-dir", "--target-dir", type=Path, help="Shared Cargo intermediate build directory (default: target)"
    )
    parser.add_argument("--prepare-only", action="store_true")
    parser.add_argument("--prepared-dir", type=Path)
    parser.add_argument(
        "--skip-examples", action="store_true", help="Skip documentation examples when building the consumer"
    )
    args = parser.parse_args()
    if args.check_only and (args.prepare_only or args.prepared_dir is not None or args.skip_examples):
        parser.error("--check-only cannot be combined with --prepare-only, --prepared-dir, or --skip-examples")
    prepared = args.prepared_dir
    if args.prepare_only and prepared is None:
        parser.error("--prepare-only requires --prepared-dir")
    directory = None
    if prepared is not None:
        if prepared.is_symlink() or (prepared.exists() and not prepared.is_dir()):
            parser.error("--prepared-dir must be a directory, not a symbolic link")
        directory = prepared.resolve() / PREPARED
        owner = directory / OWNER
        if directory.is_symlink() or (
            directory.exists() and (not directory.is_dir() or owner.is_symlink() or not owner.is_file())
        ):
            parser.error(f"--prepared-dir contains an unowned {PREPARED} entry")
        if not args.prepare_only:
            if args.archive is not None or args.build_dir is not None or args.skip_examples:
                parser.error("prepared acceptance does not use --archive, --build-dir, or --skip-examples")
            run_binary(prepared_binary(directory), directory, offline=args.offline)
            return

    build_dir = Path(
        args.build_dir
        or os.environ.get("A13N_ACCEPT_BUILD_DIR")
        or os.environ.get("A13N_ACCEPT_TARGET_DIR")
        or os.environ.get("CARGO_BUILD_BUILD_DIR")
        or ROOT / "target"
    ).resolve()
    archive_path = (args.archive or ARCHIVE).resolve()
    if directory is not None:
        if any(path.is_relative_to(directory) for path in (ROOT, build_dir, archive_path)):
            parser.error(f"{PREPARED} cannot contain the checkout, the build cache, or the archive")
        # A failed packaging attempt must not leave the previous receipt valid.
        if directory.exists():
            shutil.rmtree(directory)
    if args.archive is None:
        cargo(ROOT, dict(os.environ), "package", "--no-verify", "--locked", "--allow-dirty", "--offline")
    if directory is not None:
        directory.mkdir(parents=True, mode=0o700)
        try:
            (directory / OWNER).touch()
            package, binary = prepare(
                directory, archive_path, build_dir, offline=args.offline, skip_examples=args.skip_examples
            )
            assert binary is not None
            (directory / RECEIPT).write_text(json.dumps(receipt(directory, package, binary)) + "\n")
        except BaseException:
            shutil.rmtree(directory)
            raise
        return

    scratch = ROOT / "tmp"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="a13n-rust-consumer-", dir=scratch) as name:
        directory = Path(name)
        _, binary = prepare(
            directory,
            archive_path,
            build_dir,
            offline=args.offline,
            skip_examples=args.skip_examples,
            check_only=args.check_only,
        )
        if not args.check_only:
            assert binary is not None
            run_binary(binary, directory, offline=args.offline)


if __name__ == "__main__":
    main()
