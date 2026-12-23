# Architecture Decision Records

One file per decision, numbered, never rewritten. To change a decision, add a new
ADR that supersedes the old one and update the old one's **Status** line.

| ADR | Title | Status |
|-----|-------|--------|
| [0001](0001-gpui-and-rust-workspace.md) | gpui UI on a multi-crate Rust workspace | Accepted |
| [0002](0002-sdl-mappings-and-layout-json.md) | SDL GameControllerDB for remapping, own JSON for visual layout | Accepted |
| [0003](0003-own-component-library.md) | Own component library on plain gpui | Accepted |
| [0004](0004-diagnostics-replaces-calibration.md) | Diagnostics tab replaces Calibration | Accepted |
| [0005](0005-platforms-and-packaging.md) | Linux, Windows and macOS following ../mesh | Accepted |
| [0006](0006-typed-i18n-keys.md) | Typed i18n keys checked at compile time | Accepted |
| [0007](0007-raw-input-and-event-batching.md) | Raw input, unbounded channel, per-frame batching | Accepted |
| [0008](0008-pinned-toolchain.md) | Pinned Rust toolchain | Accepted |
| [0009](0009-own-dpad-conversion-and-linux-rumble.md) | Own d-pad conversion, and rumble through evdev on Linux | Accepted |
| [0010](0010-one-file-per-layout.md) | One file per controller layout | Accepted |
| [0011](0011-workaround-for-late-access.md) | Temporary workaround for controllers that become accessible late | Accepted, temporary |

Template: copy any ADR and keep the headings **Status / Context / Decision / Consequences**.
