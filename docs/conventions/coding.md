# Coding conventions

## Rust
* Edition 2024, toolchain from `rust-toolchain.toml`. `cargo fmt` defaults.
* `clippy -D warnings` on all targets. Prefer fixing over `#[allow]`; an `allow`
  needs a comment explaining why.
* No `unwrap()`/`expect()` outside tests and start-up in `main.rs` (NFR-QUAL-03).
  Fallible infra code returns `Result<_, InfraError>` (thiserror) and logs at the
  boundary with `log::warn!`.
* No `println!`/`eprintln!`; use the `log` crate (`env_logger` initialised in `main`).
* Public items in library crates have a `///` doc comment. Module files start with
  a `//!` comment stating the module's responsibility and the spec it implements.
* Enums that index arrays implement `const COUNT` and `const ALL: [Self; COUNT]`
  and `fn index(self) -> usize`; tests assert `ALL[i].index() == i`.
* Prefer plain data + free functions over traits; traits only for ports
  (`SettingsRepository`, `InputBackend`).

## Layering (see `docs/architecture/overview.md`)
* Core never touches gpui, gilrs, the filesystem, threads or clocks.
* Infra never touches gpui.
* `gamepad-ui` never imports `gamepad-core`.
* Views never call infra directly: they dispatch an `Action` to `AppModel`.

## Single source of truth
* Derived values (effective theme, active language, processed stick value) are
  computed on demand from the source; never stored next to it.
* Constants that describe the product (defaults, ranges, sizes) live next to the
  type they constrain (`StickDeadzone::DEFAULT_INNER`), not in views.

## Naming
* Specs: `docs/specs/NNN-kebab-title.md`; requirement IDs `FR-NNN-xx`.
* Tests: `fn <behaviour>_<condition>()`, with a `// FR-NNN-xx` comment on the first line.
* Commits: Conventional Commits (`feat(core): …`, `fix(ui): …`), body cites spec IDs.
