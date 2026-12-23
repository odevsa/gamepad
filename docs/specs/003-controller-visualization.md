# 003: Controller visualisation (Tester)

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** REF-03, REF-07, BUG-12, BUG-15, BUG-19, spec 008

## 1. Problem
The legacy "controller made of blocks" was ugly. Users expect a recognisable
drawing of *their* controller family with live feedback, plus precise numbers.

## 2. Scope
**In:** line-art drawing per layout (Xbox, PlayStation, Nintendo, Generic), live
highlighting, analog trigger opacity, stick position, per-layout labels, values panel,
event log panel.
**Out:** 3D models, gyro/touchpad visualisation (gilrs does not expose them).

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-003-01 | The drawing is vector line-art (stroked outlines, theme colours) scaled to fit the available area while keeping its aspect ratio. | manual |
| FR-003-02 | There is one geometry per `LayoutKind`; `Generic` is the fallback for unknown devices. | unit (`geometry::tests`) |
| FR-003-03 | Every `Button` and both sticks/triggers have exactly one visual element in every geometry. | unit |
| FR-003-04 | Pressed elements are filled with the theme accent; idle elements are outlined only. | manual |
| ~~FR-003-05~~ | ~~Trigger elements fill proportionally to their analog value (0–100 %), with corner radius clamped so small values render correctly.~~ Replaced by FR-003-12. | – |
| FR-003-06 | Stick caps move within their ring proportionally to raw X/Y; the ring highlights when the stick is clicked. | unit (transform) + manual |
| FR-003-07 | Labels come from the layout: Xbox A/B/X/Y, LB/RB, LT/RT, View/Menu; PlayStation ✕○□△ drawn as **shapes**, L1/R1, L2/R2, Create/Options; Nintendo B/A/Y/X (South/East/West/North), L/R, ZL/ZR, −/+; Generic A/B/X/Y, L1/R1, L2/R2, Select/Start. | unit (label table) |
| FR-003-08 | No icon or label relies on a font glyph that may be missing; symbols are SVG assets or vector shapes. | code review |
| FR-003-09 | A side panel shows stick X/Y values (3 decimals), trigger percentages and a chip per button that lights when pressed. | manual |
| FR-003-10 | An events panel lists the event log (spec 002, FR-002-12) with relative time. | manual |
| FR-003-11 | Repainting only happens on state change (no animation timers). | code review |
| FR-003-12 | The whole trigger shape is filled with the accent colour; its opacity is the analog value (0 % invisible, 100 % solid). | unit (`trigger_opacity`) + manual |
| FR-003-13 | When the side panel is taller than the window it scrolls; cards keep their full height and are never clipped. | manual |
| FR-003-14 | The PlayStation drawing follows the DualShock 4 and the Xbox drawing follows the Xbox Series pad (outline, proportions, control positions). `Generic` keeps its own neutral outline, used for unrecognised devices. | unit (own outline) + manual |
| FR-003-15 | The Xbox 360 and PlayStation 3 pads have their own drawings and labels: 360 as Xbox but Back/Start; PS3 as PlayStation but Select/Start. | unit + manual |
| FR-003-16 | For an unrecognised device (FR-008-12) the Tester shows, instead of the drawing and the logical values, all its raw controls (FR-002-14): axes as a list of progress bars (minimum = empty, maximum = full, with the percentage) and buttons as circles filled with the accent while pressed. | unit (`axis_level`) + manual |
| FR-003-17 | Raw axes and raw buttons are each numbered from 1, in the list, in the circles and in the events panel. | unit + manual |
| FR-003-18 | A single Joy-Con has its own drawing, held upright, following the reference photo: the left one (`joy-con-left`) with −, stick, four separate direction buttons and Capture; the right one (`joy-con-right`) with +, A/B/X/Y, stick and Home. Both show L/ZL or R/ZR above the body and SL/SR on the rail. | unit + manual |
| FR-003-19 | A single Joy-Con shows only the controls it has, in the drawing, the values panel and Diagnostics: one stick, one trigger and its own 11 buttons. | unit + manual |
| FR-003-20 | The A/B/X/Y buttons of the Nintendo drawings (`nintendo` and both single Joy-Cons) have no identity colours: they use the same line, label and pressed colours as the other buttons. | unit + manual |

## 5. Design notes
* `src/views/controller/geometry.rs`: pure. `ControllerGeometry { view_box: Size,
  body: Vec<PathCmd>, elements: Vec<Element> }`, `Element { control: Control,
  shape: Shape, label: Label }`. Coordinates in a virtual view box (e.g. 480×300).
* `src/views/controller/painter.rs`: gpui `canvas` that maps geometry → `PathBuilder`
  using a fit transform (`fit_transform(view_box, bounds)`, pure + tested).
* Geometries are built once (`std::sync::LazyLock`) per layout.

```
┌ Sidebar ┐┌──────────── Header: name · layout · VID:PID · power · rate ───────────┐
│ ● Pad A ││ [Tester] [Diagnostics]                                                │
│   Pad B ││ ┌───────────── drawing ──────────────┐ ┌─ Values ───────────────┐     │
│         ││ │      (line-art controller)          │ │ LS  x +0.012 y -0.004  │     │
│         ││ │                                     │ │ LT ███████░░░ 70 %     │     │
│ ⚙       ││ └─────────────────────────────────────┘ │ [A][B][X][Y][LB]...    │     │
└─────────┘└─────────────────────────────────────────┴────────────────────────┘     ┘
```

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-22 | FR-003-05 replaced by FR-003-12. | Product owner: the growing fill left the trigger outline; show pressure as opacity. |
| 2026-12-22 | FR-003-13 added. | The side panel was cut off and did not scroll. |
| 2026-12-22 | FR-003-14 added. | Product owner: the PS4 and Xbox Series drawings did not look like the real pads (reference photos given). |
| 2026-12-22 | FR-003-15 added (`LayoutKind::Xbox360`, `LayoutKind::PlayStation3`). | Product owner request, reference photos given. |
| 2026-12-22 | FR-003-16 and FR-003-17 added; they narrow FR-003-02 and FR-003-14: the generic drawing is now only for devices with an SDL mapping. | Product owner: a DIY steering wheel makes no sense on a gamepad drawing. Diagnostics keeps its logical sticks and triggers. |
| 2026-12-22 | FR-003-18 and FR-003-19 added (`LayoutKind::JoyConLeft`, `LayoutKind::JoyConRight`); FR-003-19 narrows FR-003-03: a Joy-Con drawing has each of *its* controls exactly once. | Product owner request, reference photo given: a single Joy-Con was drawn as a full Nintendo pad. |
| 2026-12-22 | FR-003-20 added; it narrows FR-005-08. | Product owner: the right Joy-Con's buttons must have the same colour as the other lines. |
| 2026-12-22 | FR-003-20 extended from the single Joy-Cons to the `nintendo` drawing. | Product owner: the real Switch Pro Controller has no coloured buttons. |
