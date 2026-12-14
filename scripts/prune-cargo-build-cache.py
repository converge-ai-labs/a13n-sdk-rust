"""Keep reusable registry artifacts in the shared Cargo 1.97 build directory."""

import argparse
import re
import shutil
from pathlib import Path

PACKAGE = r"a13n(?:-service-cli|-consumer-acceptance)?"
TARGET = r"(?:a13n(?:_service_cli|_consumer_acceptance)?|integration|docs_\w+_\d+)"
CARGO_HASH = r"[0-9a-f]{16}"
PACKAGE_DIR = re.compile(rf"{PACKAGE}-{CARGO_HASH}")
ARTIFACT = re.compile(rf"(?:lib)?{TARGET}-{CARGO_HASH}(?:\..+)?")


def is_real_dir(path: Path) -> bool:
    return not path.is_symlink() and path.is_dir()


def prune(cache: Path) -> None:
    if not is_real_dir(cache):
        return
    # The Linux workflows build host artifacts only. Fingerprints and build scripts
    # are named after packages; files in deps are named after Rust targets.
    for profile in (cache / "debug", cache / "release"):
        if not is_real_dir(profile):
            continue
        incremental = profile / "incremental"
        if is_real_dir(incremental):
            shutil.rmtree(incremental)
        for directory in (profile / ".fingerprint", profile / "build"):
            if is_real_dir(directory):
                for entry in directory.iterdir():
                    if PACKAGE_DIR.fullmatch(entry.name) and is_real_dir(entry):
                        shutil.rmtree(entry)
        deps = profile / "deps"
        if is_real_dir(deps):
            for entry in deps.iterdir():
                if ARTIFACT.fullmatch(entry.name) and (entry.is_symlink() or entry.is_file()):
                    entry.unlink()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    prune(parser.parse_args().cache)
