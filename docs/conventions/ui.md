# UI conventions

## Visual language
* Calm, modern desktop UI: generous spacing (4 px grid), rounded corners
  (`radius_sm` 6, `radius_md` 10, `radius_lg` 14), 1 px borders, no heavy shadows.
* Hierarchy through typography and surface elevation, not colour. The accent colour
  is reserved for *active input* and primary actions; that keeps live feedback
  readable.
* The controller is line-art: `controller_line` strokes at 2 px, idle parts not
  filled, active parts filled with `accent`.
* Shoulder buttons are always separate shapes above the controller's body, trigger on
  top and bumper below it, even when the real pad shows them attached (FR-003-24).

## Rules
* Every colour comes from `cx.theme().<token>`; every string from `t(TextKey::…)`.
* Every icon comes from `IconName`; never a font glyph or emoji (BUG-12).
* Compose screens from `gamepad-ui` components. If a pattern repeats twice, extract a
  component (skill `add-ui-component`).
* Every interactive element gets an `id`, keyboard focus and a visible focus ring.
* Empty, loading and unsupported states are designed, never blank.
* Numeric readouts use tabular (monospace) digits so values don't jitter.

## Layout
* Window default 1180×760, minimum 800×560.
* Sidebar 248 px fixed; content fluid. Tester: drawing area flexes, values panel
  340 px, scrolling on its own; below 1000 px wide it moves under the drawing.
* A scroll container holds one content element and is never itself a flex column:
  its children would shrink to fit and be clipped instead of overflowing.
* The app draws its own title bar (spec 012); it is the only drag area of the window.
