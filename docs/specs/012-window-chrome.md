# 012: Window chrome

**Status:** Implementing (requested by the product owner on 2026-12-22; manual checklist pending)  ·  **Related:** NFR-UX-01, NFR-UX-04, spec 010

## 1. Problem
The system title bar takes a row of the window and does not match the app theme.
The product owner wants it hidden, with the app drawing its own top bar.

## 2. Scope
**In:** app-drawn title bar (icon, name, close button), dragging, maximise by
double-click, window border and resize handles where the OS stops providing them.
**Out:** minimise and maximise buttons, tabs in the title bar.

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-012-01 | The system title bar is hidden; the app shows its own bar at the top of every view, in theme colours. | manual |
| FR-012-02 | The bar has a close button that closes the window and quits the app. macOS keeps its native window buttons instead. | manual |
| FR-012-03 | Double-clicking the bar maximises the window, or restores it when maximised (macOS: the action chosen in the system settings). | manual |
| FR-012-04 | Dragging the bar moves the window. Pressing the close button never does. | manual |
| FR-012-05 | On Linux the window keeps a border, rounded corners and 10 px resize handles on every side and corner. Sides that are tiled or maximised have none. | unit (`window::tests`) + manual |
| FR-012-06 | If the compositor insists on its own title bar, the app hides its close button so there are not two. | manual |

## 4. Acceptance criteria
```gherkin
Scenario: Maximise and restore from the bar
  Given a window that is not maximised
  When the user double-clicks the top bar twice in a row
  Then the window is maximised and then restored to its previous size
```

## 5. Design notes
`gamepad_ui::components::{WindowFrame, TitleBar, window_corners}`; domain-agnostic.
`WindowOptions` asks for client decorations (Linux) and a transparent title bar
(macOS, Windows). A window move starts on the first drag, not on press, because the
compositor swallows the following events and a double-click would never arrive. gpui
clips to rectangles, so elements painted into a window corner round it themselves
with `window_corners`.

## 7. Traceability
| Requirement | Code | Test |
|-------------|------|------|
| FR-012-01..04, 06 | `crates/gamepad-ui/src/components/window.rs`, `src/views/shell.rs`, `src/main.rs` | manual |
| FR-012-05 | `resize_edge`, `corner_radii` | `window::tests` |

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-22 | The bar shows the full-colour app icon `assets/gamepad.svg`. | Product owner request. |
