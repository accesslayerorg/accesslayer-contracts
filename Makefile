.PHONY: fmt fmt-check clippy test check ci wasm wasm-release repro-check verify-deployment release-metadata-check tooling-tests

## Code formatting targets
fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

## Linting target
clippy:
	cargo clippy --workspace --all-targets -- -D warnings

## Test target
test:
	cargo test --workspace

## Basic compilation check
check:
	cargo check --workspace

## Refresh the committed WASM test fixture used by the upgrade tests.
##
## The fixture is checked in so the test suite compiles in CI without a WASM
## toolchain. That is what makes it go stale: after any change to the contract's
## code, re-run this and commit the refreshed fixture alongside the code change.
## The upgrade tests assert against the real build, so a stale fixture silently
## tests yesterday's contract.
WASM_TARGET := wasm32v1-none

wasm:
	rustup target add $(WASM_TARGET)
	cargo build --release --target $(WASM_TARGET) -p creator-keys
	mkdir -p creator-keys/test_wasm
	cp target/$(WASM_TARGET)/release/creator_keys.wasm creator-keys/test_wasm/contract.wasm
	@echo "Refreshed test fixture - commit it with your contract changes."
	@echo "Note: creator-keys-factory/test_wasm/ is NOT refreshed here. Despite living"
	@echo "under the factory, that fixture stands in for the creator-keys logic the"
	@echo "factory deploys, not the factory itself. The factory tests only assert on"
	@echo "registry addresses and never invoke the deployed contract, so a small"
	@echo "placeholder is sufficient there."

## Reproducible release wasm: pinned Docker build from the committed ref.
wasm-release:
	scripts/build-wasm.sh

## Build twice in clean containers and fail if the hashes differ.
repro-check:
	scripts/repro-check.sh

## Rebuild a ref, fetch a deployed contract and compare wasm hashes.
## Usage: make verify-deployment ARGS="--ref v0.1.0 --contract-id C... --network testnet"
verify-deployment:
	scripts/verify-deployment.sh $(ARGS)

## Check releases.json against the pinned tool versions.
release-metadata-check:
	python3 scripts/release-metadata.py validate

## Hermetic tests for the verification/release tooling.
tooling-tests:
	bash scripts/tests/run-tests.sh

## Full CI workflow: runs format check, lint, tests, and compilation
## This is the standard check sequence to run before pushing to a branch
ci: fmt-check clippy test check
	@echo "✓ All CI checks passed"

## Convenience alias for running format checks and fixes
fmt-fix:
	cargo fmt --all

## Run all checks in sequence (alias for ci)
all-checks: ci
