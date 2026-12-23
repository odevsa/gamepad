# ADR-0001: gpui UI on a multi-crate Rust workspace

**Status:** Accepted (2026-12-21)

## Context
The legacy app (iced 0.13) mixed state, I/O and drawing in a few files. The product
owner requires gpui, clean and scalable architecture, unit tests and an
AI-friendly codebase.

## Decision
* UI framework: `gpui` + `gpui_platform` from crates.io (0.3.x).
* Cargo workspace with one binary crate at the root and five library crates under
  `crates/` (see [overview](../overview.md)). Pure crates have no gpui or I/O
  dependency so they compile and test in seconds.

## Consequences
* Fast feedback loop: `cargo test -p gamepad-core` does not build gpui.
* Crate boundaries make the dependency rule mechanically checkable.
* gpui is pre-1.0: API changes are absorbed by `gamepad-ui` and `src/views` only.
