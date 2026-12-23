---
name: add-controller-layout
description: Support a new controller family (new drawing) or add a detection rule for a device. Use when a controller shows the wrong drawing/labels or a new family must be supported.
---

# Add a controller layout or detection rule

## New layout or just a rule? (FR-003-25)
* Similar controllers with the **same buttons** share one layout: add only a rule.
* Controllers with **different buttons** get one layout each, even if they look alike
  (Xbox One and Xbox Series differ by Share). Reuse the drawing of the similar one, as
  `xbox_series.rs` does, instead of copying it.

## Only a detection rule (existing family)
1. Find vendor/product ids (Linux: `lsusb`; the app header shows `VID:PID`).
2. Add a rule to `data/layouts.json` (`{"layout":"playstation","vendor":"054c","product":"0ce6","name_contains":null}`),
   more specific rules first.
3. Add a test case in `gamepad-core` `layout::rules::tests` (embedded rules table). `just test-core`.

## A new family (new drawing)
1. Write/amend a spec (skill `spec-new`) – a new `LayoutKind` is a product decision.
2. Create `crates/gamepad-core/src/layout/<name>.rs` (ADR-0010) with a `LAYOUT`: name,
   face buttons, labels, missing buttons and drawing. Copy the closest pad: `wii_u_pro.rs`
   for a usual pad (`FullPad`), `playstation_3.rs` for one with its own shapes. Tests
   require every button the pad has to appear exactly once.
   **Shoulder buttons are never part of the body outline** (FR-003-24, tested): draw the
   trigger and, below it, the bumper as separate shapes above the body, with gaps, even
   when the reference photo shows them attached. Trace only the rest of the pad.
3. Register it in `layout/mod.rs`: a `mod` line and a line in `layouts!`. The enum, the
   lookups, the name on screen and the generic tests follow. Then add its detection
   rules to `data/layouts.json` with a test case, as above, and its row in `README.md`.
4. Run `just preview-geometry` and look at `target/geometry-preview/<Layout>.svg`
   (render to PNG with `rsvg-convert` to inspect it as an image).
5. Add an icon for the sidebar (`IconName`) if needed.
6. SDL `misc1` arrives as `Button::Capture`; a layout has it if its drawing does (FR-008-17).
7. Remapping problems are NOT fixed here: add an SDL GameControllerDB line to
   `data/gamecontrollerdb_extra.txt` instead (FR-008-09, ADR-0002).
