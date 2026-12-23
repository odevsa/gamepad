# ADR-0008: Pinned Rust toolchain

**Status:** Accepted (2026-12-21)

## Context
gpui 0.3 uses library APIs stabilised after Rust 1.97 (`str::trim_prefix`).

## Decision
`rust-toolchain.toml` pins the toolchain (currently 1.100.1) with rustfmt and clippy.
The release workflows use the same file. Bump it deliberately in its own change.

## Consequences
Reproducible builds for humans, release workflows and AI agents; rustup installs the toolchain
automatically on first `cargo` invocation.
