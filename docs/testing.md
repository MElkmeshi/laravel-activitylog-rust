---
title: Testing
weight: 99
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
cargo test --locked --workspace --doc --all-features
cargo doc --locked --workspace --no-deps --all-features
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

Run `./scripts/check` for the package-specific checks, including executable documentation examples. CI also runs the same Cargo checks from the bundled `framework/` workspace.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.89.0 --profile minimal
cargo +1.89.0 test --locked --workspace --all-targets --all-features
cargo +1.89.0 test --locked --workspace --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

Also run these MSRV and audit checks from the `framework/` directory. An audit requires access to the RustSec advisory database.

CI runs stable checks on Linux, macOS and Windows, and separate MSRV and audit jobs on Linux. This package and its bundled framework are unpublished; no packaging or release step runs.
