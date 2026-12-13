"""Accept the packaged Rust SDK as an independent, extracted-crate consumer.

Run with --offline for the local TCP/serialization checks. Without it, the
caller must provide the pinned disposable Service fixture through A13N_* variables.
This never publishes the crate or resolves an SDK path into the source checkout.
"""

import argparse
import os
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = ROOT / "target/package/a13n-0.0.0.crate"


def packages(lock: Path) -> dict[tuple[str, str], str]:
    data = tomllib.loads(lock.read_text())
    return {
        (package["name"], package["version"]): package.get("checksum", "")
        for package in data["package"]
        if package["name"] not in {"a13n", "a13n-consumer-acceptance"}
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
        cargo(
            consumer,
            env,
            "clippy",
            "--bin",
            "a13n-consumer-acceptance",
            "--locked",
            "--offline",
            *flags,
            "--",
            "-D",
            "warnings",
            "-D",
            "clippy::large_enum_variant",
        )

    ordered = consumer.with_name("ordered-consumer")
    (ordered / "src").mkdir(parents=True)
    shutil.copyfile(consumer / "src/main.rs", ordered / "src/main.rs")
    shutil.copyfile(consumer / "Cargo.lock", ordered / "Cargo.lock")
    (ordered / "Cargo.toml").write_text(
        (consumer / "Cargo.toml")
        .read_text()
        .replace('serde_json = "1"', 'serde_json = { version = "1", features = ["preserve_order"] }')
    )
    cargo(ordered, env, "metadata", "--offline", "--format-version", "1", "--no-deps")
    tree = subprocess.check_output(
        ["cargo", "tree", "-e", "features", "-i", "serde_json", "--offline"],
        cwd=ordered,
        env=env,
        text=True,
    )
    if 'feature "preserve_order"' not in tree:
        raise AssertionError("The explicit serde_json/preserve_order opt-in was not tested")
    cargo(ordered, env, "clippy", "--locked", "--offline", "--", "-D", "warnings", "-D", "clippy::large_enum_variant")
    print(
        "Independent default, no-default, raw, realtime and explicitly ordered consumers passed strict Clippy",
        flush=True,
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--archive", type=Path, help="Use an already packaged SDK instead of running cargo package")
    args = parser.parse_args()
    archive_path = args.archive or ARCHIVE
    if args.archive is None:
        subprocess.run(
            ["cargo", "package", "--no-verify", "--locked", "--allow-dirty", "--offline"], cwd=ROOT, check=True
        )
    scratch = ROOT / "tmp"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="a13n-rust-consumer-", dir=scratch) as directory:
        temporary = Path(directory)
        with tarfile.open(archive_path) as archive:
            for member in archive.getnames():
                relative = member.split("/", 1)[-1]
                if relative.startswith(("tmp/", "a13n-service-cli/")):
                    raise AssertionError("SDK archive contains scratch files or the separate CLI")
            archive.extractall(temporary / "package", filter="data")
        package = temporary / "package/a13n-0.0.0"
        if not (package / "src/lib.rs").is_file():
            raise AssertionError("The .crate archive lacks its library source")
        consumer = temporary / "consumer"
        (consumer / "src").mkdir(parents=True)
        shutil.copyfile(ROOT / "scripts/acceptance/main.rs", consumer / "src/main.rs")
        (consumer / "Cargo.toml").write_text(
            '[package]\nname = "a13n-consumer-acceptance"\nversion = "0.0.0"\n'
            'edition = "2024"\n\n[workspace]\n\n[features]\n'
            'default = ["a13n/default"]\nraw = ["a13n/raw"]\nrealtime = ["a13n/realtime"]\n\n[dependencies]\n'
            f'a13n = {{ path = "{package.as_posix()}", default-features = false }}\n'
            'futures-util = { version = "0.3", default-features = false, features = ["std"] }\n'
            'serde_json = "1"\n'
            'tokio = { version = "1", features = ["macros", "rt-multi-thread", "time", "net", "io-util"] }\n'
        )
        # Carry the SDK's exact dependency resolutions into the independent app.
        shutil.copyfile(ROOT / "Cargo.lock", consumer / "Cargo.lock")
        subprocess.run(
            ["cargo", "metadata", "--offline", "--format-version", "1"],
            cwd=consumer,
            stdout=subprocess.DEVNULL,
            check=True,
        )
        installed = packages(consumer / "Cargo.lock")
        source = packages(ROOT / "Cargo.lock")
        for name_version, checksum in installed.items():
            if name_version not in source or source[name_version] != checksum:
                raise AssertionError(f"Consumer changed SDK dependency resolution: {name_version}")
        env = {**os.environ, "CARGO_TARGET_DIR": str(temporary / "target")}
        if args.offline:
            check_feature_matrix(consumer, env)
        # Every SDK guide Rust block is a complete offline-compilable application.
        # Compile against the same extracted artifact, never the source checkout.
        examples = consumer / "src/bin"
        examples.mkdir()
        count = 0
        for guide in [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md"))]:
            blocks = re.findall(r"```rust(?:,[^\n]*)?\n(.*?)\n```", guide.read_text(), re.DOTALL)
            for index, block in enumerate(blocks):
                (examples / f"docs_{guide.stem.replace('-', '_')}_{index}.rs").write_text(block + "\n")
                count += 1
        subprocess.run(
            ["cargo", "check", "--bins", "--locked", "--offline"], cwd=consumer, env=env, check=True, timeout=480
        )
        print(f"Installed crate compiled {count} complete documentation examples", flush=True)
        command = ["cargo", "run", "--bin", "a13n-consumer-acceptance", "--locked", "--offline", "--quiet", "--"]
        if args.offline:
            command.append("--offline")
        subprocess.run(command, cwd=consumer, env=env, check=True, timeout=480)
        if (consumer / "Cargo.toml").read_text().count(str(package)) != 1:
            raise AssertionError("Consumer must depend only on the extracted crate")
        print("Isolated Rust .crate archive consumer passed", flush=True)


if __name__ == "__main__":
    main()
