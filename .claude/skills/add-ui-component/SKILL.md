---
name: add-ui-component
description: Add a reusable, themed component to the gamepad-ui library. Use when a view needs a widget that does not exist yet or a UI pattern repeats in two places.
---

# Add a UI component

1. Check `crates/gamepad-ui/src/components/` first: extend an existing component with
   a variant before adding a new one.
2. Create `components/<name>.rs`:
   * `#[derive(IntoElement)] pub struct Name { id: ElementId, … }` with a builder API;
   * `impl RenderOnce` reading **only** theme tokens (`cx.theme()`), metrics from
     `theme.metrics`, icons via `Icon::new(IconName::…)`;
   * interactive: `.id(..)`, hover/active styles, `.track_focus` or tab index and a
     focus ring with `theme.focus_ring`; disabled state;
   * no domain types (no `gamepad-core` import), no strings: labels come in as
     `SharedString` from the caller.
3. Put pure logic (value↔position maths, formatting) in free functions and unit test
   them (`// FR-010-06`).
4. Re-export it in `components/mod.rs` and `prelude.rs`; add a doc comment with a
   usage example.
5. Update spec 010's component list (Amendments) and `just verify`.
