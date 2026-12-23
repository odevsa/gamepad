# ADR-0010: One file per controller layout

**Status:** Accepted (2026-12-23)

## Context
The data of a controller family was spread out: the enum and label table in
`layout.rs`, five places in `geometry.rs`, one text key translated in 14 languages, and
a match from layout to key. Adding the Wii U Pro touched 19 files, and several edits
were in lines shared with other controllers, so a new pad could break an old one.

## Decision
* `gamepad-core/src/layout/` has **one file per controller**. Its `LAYOUT` holds the
  name, the labels, the tints, the missing buttons and the drawing. The Joy-Con
  layouts (left, right, pair) reuse one drawing and share a file.
* The `layouts!` list in `layout/mod.rs` generates `LayoutKind`, `LayoutKind::ALL`, the
  lookups and the cached geometry.
* The drawings move from the binary to `gamepad-core`. They are pure data, so the
  dependency rule holds. Mapping them to the screen stays in `src/views/controller/`.
* One text, `LayoutNamed` (`"{name} layout"`), serves every named layout, because
  product names are not translated. The generic layout keeps its own text.

Rejected:
* **Finding the files with `build.rs`**: saves two lines and hides where things come from.
* **Detection rules inside each file**: their order matters across controllers (a
  combined Joy-Con pair must be tested before the left Joy-Con), and users override
  them in the same format. They stay in `data/layouts.json` (ADR-0002).
* **Drawings as JSON or SVG**: loses compile-time checks; only useful if users should
  add layouts without a build.

## Consequences
* A new controller needs its file, two lines in `layout/mod.rs` and its rules in
  `data/layouts.json`. The compiler rejects a layout with a missing field.
* The tests that run over `LayoutKind::ALL` cover it without changes.
* `just preview-geometry` no longer builds gpui.
* German shows "Xbox 360-Layout" instead of "Xbox-360-Layout" (same for PlayStation 3).
