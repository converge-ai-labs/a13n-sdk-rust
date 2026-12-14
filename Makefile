.DEFAULT_GOAL := help
# Share intermediates between the SDK and installed consumer, not the CLI.
export CARGO_BUILD_BUILD_DIR ?= $(CURDIR)/target
SDK_GATE := lint-sdk test-sdk accept-installed-check
CLI_PYTHON_GATE := lint-python typecheck test-python cli-check cli-test
.PHONY: help install hooks-install hooks-check generate format lint lint-sdk lint-python typecheck test test-sdk test-python build package accept-installed accept-installed-check check check-all cli-check cli-test cli-test-release cli-build cli-check-all

help:
	@echo 'install | hooks-install | hooks-check | generate | format | lint | typecheck | check | test | build | package | accept-installed | accept-installed-check | cli-check-all | check-all'

install:
	uv sync --locked
	cargo fetch --locked
	cargo fetch --locked --manifest-path a13n-service-cli/Cargo.toml

hooks-install:
	uv run --locked pre-commit install

hooks-check:
	uv run --locked pre-commit run --all-files --show-diff-on-failure

generate:
	uv run --locked python codegen/generate.py

format:
	git ls-files -z -- '*.md' ':!:contract/semantics/**' | xargs -0 uv run --locked mdformat --number
	cargo fmt
	rustfmt --edition 2024 scripts/acceptance/*.rs
	cargo fmt --manifest-path a13n-service-cli/Cargo.toml
	uv run --locked ruff check --fix .
	uv run --locked ruff format .

lint: lint-sdk lint-python

lint-sdk:
	cargo fmt -- --check
	rustfmt --edition 2024 --check scripts/acceptance/*.rs
	cargo clippy --lib --test integration --all-features --locked -- -D warnings

lint-python:
	git ls-files -z -- '*.md' ':!:contract/semantics/**' | xargs -0 uv run --locked mdformat --check --number
	uv run --locked ruff check --no-fix .
	uv run --locked ruff format --check .

typecheck:
	uv run --locked pyright

test: test-sdk test-python

test-sdk:
	cargo test --all-features --locked

test-python:
	uv run --locked python -m pytest

build:
	cargo build --all-features --locked

package:
	cargo package --locked --allow-dirty

accept-installed:
	uv run --locked python scripts/accept-installed.py --offline

accept-installed-check:
	uv run --locked python scripts/accept-installed.py --check-only

cli-check cli-test cli-test-release cli-build: override export CARGO_BUILD_BUILD_DIR := $(CURDIR)/a13n-service-cli/target

cli-check:
	cargo fmt --manifest-path a13n-service-cli/Cargo.toml -- --check
	cargo clippy --manifest-path a13n-service-cli/Cargo.toml --all-targets --all-features --locked -- -D warnings

cli-test:
	cargo test --manifest-path a13n-service-cli/Cargo.toml --all-features --locked

cli-test-release:
	cargo test --release --test integration --manifest-path a13n-service-cli/Cargo.toml --all-features --locked

cli-build:
	cargo build --manifest-path a13n-service-cli/Cargo.toml --all-features --locked

cli-check-all: cli-check cli-test

check: lint typecheck cli-check

check-all: install
ifeq ($(CI_PARALLEL),1)
	+@python3 scripts/check-all.py "$(MAKE)" "$(SDK_GATE)" "$(CLI_PYTHON_GATE)"
else
	+$(MAKE) -j1 $(SDK_GATE)
	+$(MAKE) -j1 $(CLI_PYTHON_GATE)
endif
