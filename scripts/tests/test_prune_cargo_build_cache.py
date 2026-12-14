"""Check which Cargo artifacts are retained in the shared CI cache."""

import importlib.util
from pathlib import Path

import pytest


@pytest.fixture
def prune_cache():
    spec = importlib.util.spec_from_file_location(
        "prune_cache", Path(__file__).resolve().parents[1] / "prune-cargo-build-cache.py"
    )
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.prune


@pytest.mark.parametrize("profile", ["debug", "release"])
def test_prune_keeps_registry_artifacts(prune_cache, tmp_path, profile):
    removed = [
        "deps/liba13n-0123456789abcdef.rlib",
        "deps/a13n_service_cli-0123456789abcdef",
        "deps/a13n_consumer_acceptance-0123456789abcdef.d",
        "deps/integration-0123456789abcdef",
        "deps/docs_README_0-0123456789abcdef.d",
        ".fingerprint/a13n-0123456789abcdef/lib-a13n",
        ".fingerprint/a13n-service-cli-0123456789abcdef/test-integration-test-integration",
        ".fingerprint/a13n-consumer-acceptance-0123456789abcdef/bin-docs_README_0",
        "build/a13n-0123456789abcdef/output",
        "incremental/a13n-unstable/something.o",
    ]
    kept = [
        "deps/libclap-0123456789abcdef.rlib",
        "deps/libclap_complete-0123456789abcdef.rmeta",
        "deps/liba13n_helpers-0123456789abcdef.rlib",
        "deps/libintegration_utils-0123456789abcdef.rlib",
        "deps/libdocs_macros-0123456789abcdef.so",
        ".fingerprint/clap-0123456789abcdef/lib-clap",
        ".fingerprint/clap_complete-0123456789abcdef/lib-clap_complete",
        ".fingerprint/a13n-helpers-0123456789abcdef/lib-a13n_helpers",
        "build/serde-0123456789abcdef/output",
    ]
    for name in removed + kept:
        file = tmp_path / profile / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(name)

    prune_cache(tmp_path)
    prune_cache(tmp_path)

    assert not (tmp_path / profile / "incremental").exists()
    assert set(
        p.relative_to(tmp_path / profile).as_posix() for p in (tmp_path / profile).rglob("*") if p.is_file()
    ) == set(kept)
    for name in kept:
        assert (tmp_path / profile / name).read_text() == name


def test_missing_cache_is_a_no_op(prune_cache, tmp_path):
    prune_cache(tmp_path / "not-created")
    assert not (tmp_path / "not-created").exists()
