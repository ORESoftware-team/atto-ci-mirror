# Testing — ah-blockchain-ethereum

## What runs in CI

`.github/workflows/ci.yml` runs the same gate on every push and pull request, pinned to Rust 1.85.1:

1. `cargo fmt --all --check`
2. `cargo clippy --all-targets --all-features --locked -- -D warnings`
3. `cargo test --all-targets --all-features --locked` (debug profile)
4. `cargo test --all-targets --all-features --locked` (release profile)

plus a repo-hygiene check that rejects `*.py`-family files and symlinks tracked in git.

## Test layout

- `src/lib.rs` — the library; unit tests live beside the code they exercise.
- `tests/public_api_tests.rs` — integration tests written as an external crate. They exercise the public API only (no crate internals), use no dependencies beyond std, are deterministic (no network, no sleeps, no `#[ignore]`), and assert meaningful outcomes including at least one rejection/failure path per behaviour.

## Running locally

```bash
rustup run 1.85.1 cargo fmt --all --check
rustup run 1.85.1 cargo clippy --all-targets --all-features --locked -- -D warnings
rustup run 1.85.1 cargo test --all-targets --all-features --locked
rustup run 1.85.1 cargo test --all-targets --all-features --locked --release
```

## Evidence

All four commands pass locally on branch `test/public-api-v1` with toolchain 1.85.1 (verified 2026-12-20).
