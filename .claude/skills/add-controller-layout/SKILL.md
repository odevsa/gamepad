---
name: add-controller-layout
description: Support a new controller family (new drawing) or add a detection rule for a device. Use when a controller shows the wrong drawing/labels or a new family must be supported.
---

# Add a controller layout or detection rule

## Only a detection rule (existing family)
1. Find vendor/product ids (Linux: `lsusb`; the app header shows `VID:PID`).
2. Add a rule to `data/layouts.json` (`{"layout":"playstation","vendor":"054c","product":"0ce6","name_contains":null}`),
   more specific rules first.
3. Add a test case in `gamepad-core` `layout::tests` (embedded rules table). `just test-core`.

## A new family (new drawing)
1. Write/amend a spec (skill `spec-new`) – a new `LayoutKind` is a product decision.
2. Add the `LayoutKind` variant (`crates/gamepad-core/src/layout.rs`): serde key,
   label table (`labels()` – face buttons, bumpers, triggers, sticks, menu buttons).
3. Add its geometry in `src/views/controller/geometry.rs` (virtual view box,
   body outline path, one element per control). Tests require every `Button`, both
   sticks and both triggers to appear exactly once.
4. Run `just preview-geometry` and look at `target/geometry-preview/<Layout>.svg`
   (render to PNG with `rsvg-convert` to inspect it as an image).
5. Add an icon for the sidebar (`IconName`) if needed.
6. Remapping problems are NOT fixed here: add an SDL GameControllerDB line to
   `data/gamecontrollerdb_extra.txt` instead (FR-008-09, ADR-0002).
