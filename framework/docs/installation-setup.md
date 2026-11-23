---
title: Installation & setup
weight: 2
---

Use Rust stable with rustfmt and Clippy. The minimum supported compiler is 1.89. The workspace uses edition 2024. Bundled SQLite needs a C compiler; no PHP, Node, external database, or credentials are needed.

From the `framework` directory:

```sh
cargo build --locked --workspace
./scripts/check
cargo run --locked --bin standin-artisan -- health:check
```

This is unpublished code. In another local package, add `spatie-laravel-contracts` as a path dependency pointing to `crates/contracts`. Add `spatie-laravel-standin` only to the test application or development dependencies. Do not add the stand-in to package domain code.

The lockfile records the tested dependency graph. The `rust-toolchain.toml` file installs rustfmt and Clippy when rustup selects the toolchain. Install `cargo-audit` with `cargo install cargo-audit --locked` for the dependency check in `scripts/check`. Install MSRV separately with `rustup toolchain install 1.89.0 --profile minimal` when testing it.

On an orb with a C compiler, run `./.agents/setup` to install a missing Rust toolchain and fetch locked dependencies. It can be rerun.

The repository's [quality workflow](../../.github/workflows/quality.yml) checks the package and framework on Linux, Windows and macOS, and tests the minimum supported Rust version.
