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
| FR-003-02 | There is one geometry per `LayoutKind`; `Generic` is the fallback for unknown devices. | unit (`layout::tests`) |
| FR-003-03 | Every `Button` and both sticks/triggers have exactly one visual element in every geometry. | unit |
| FR-003-04 | Pressed elements are filled with the theme accent; idle elements are outlined only. | manual |
| ~~FR-003-05~~ | ~~Trigger elements fill proportionally to their analog value (0–100 %), with corner radius clamped so small values render correctly.~~ Replaced by FR-003-12. | – |
| FR-003-06 | Stick caps move within their ring proportionally to raw X/Y; the ring highlights when the stick is clicked. | unit (transform) + manual |
| FR-003-07 | Labels come from the layout: Xbox A/B/X/Y, LB/RB, LT/RT, View/Menu; PlayStation ✕○□△ drawn as **shapes**, L1/R1, L2/R2, Share/Options (Create/Options on PS5); Nintendo B/A/Y/X (South/East/West/North), L/R, ZL/ZR, −/+; Generic A/B/X/Y, L1/R1, L2/R2, Select/Start. | unit (label table) |
| FR-003-08 | No icon or label relies on a font glyph that may be missing; symbols are SVG assets or vector shapes. | code review |
| FR-003-09 | A side panel shows stick X/Y values (3 decimals), trigger percentages and a chip per button that lights when pressed. | manual |
| FR-003-10 | An events panel lists the event log (spec 002, FR-002-12) with relative time. | manual |
| FR-003-11 | Repainting only happens on state change (no animation timers). | code review |
| FR-003-12 | The whole trigger shape is filled with the accent colour; its opacity is the analog value (0 % invisible, 100 % solid). | unit (`trigger_opacity`) + manual |
| FR-003-13 | When the side panel is taller than the window it scrolls; cards keep their full height and are never clipped. | manual |
| FR-003-14 | The PlayStation drawing follows the DualShock 4 and the Xbox drawings follow the Xbox Series pad (outline, proportions, control positions). `Generic` keeps its own neutral outline, used for unrecognised devices. | unit (own outline) + manual |
| FR-003-15 | The Xbox 360 and PlayStation 3 pads have their own drawings and labels: 360 as Xbox but Back/Start; PS3 as PlayStation but Select/Start. | unit + manual |
| FR-003-16 | For an unrecognised device (FR-008-12) the Tester shows, instead of the drawing and the logical values, all its raw controls (FR-002-14): axes as a list of progress bars (minimum = empty, maximum = full, with the percentage) and buttons as circles filled with the accent while pressed. | unit (`axis_level`) + manual |
| FR-003-17 | Raw axes and raw buttons are each numbered from 1, in the list, in the circles and in the events panel. | unit + manual |
| FR-003-18 | A single Joy-Con has its own drawing, held upright, following the reference photo: the left one (`joy-con-left`) with −, stick, four separate direction buttons and Capture; the right one (`joy-con-right`) with +, A/B/X/Y, stick and Home. Both show L/ZL or R/ZR above the body and SL/SR on the rail. | unit + manual |
| FR-003-19 | A single Joy-Con shows only the controls it has, in the drawing, the values panel and Diagnostics: one stick, one trigger and its own 11 buttons. | unit + manual |
| FR-003-20 | The A/B/X/Y buttons of the Nintendo drawings (`nintendo` and both single Joy-Cons) have no identity colours: they use the same line, label and pressed colours as the other buttons. | unit + manual |
| FR-003-21 | The Wii U Pro Controller (`wii-u-pro`) has its own drawing, following the reference photo: both sticks on top, d-pad and A/B/X/Y below them and closer to the centre, Select, Home and Start in one row. Labels as Nintendo but Select/Start; no identity colours. Its Power button and player LEDs are decorations: the pad does not report them. | unit + manual |
| FR-003-22 | The PlayStation 3 drawing follows the DualShock 3 reference photo: shoulder lobes that are part of the body, large round panels in front of them, a cross-shaped recess in each, four separate d-pad keys, sticks in round housings that bulge out of the lower edge, a rectangular Select, and a triangular Start. L1/R1 and L2/R2 are separate shapes above the body, as in the other full-pad drawings. | unit + manual |
| FR-003-23 | Two Joy-Cons combined into one controller (`joy-con-pair`) have their own drawing, following the reference photo: both Joy-Cons upright in the Joy-Con grip, with its centre and two handles. Same controls and positions as the single drawings, without rails, SL and SR. Capture is a live button (FR-008-17) and Home is `mode`. No identity colours. | unit + manual |
| FR-003-24 | In every layout the shoulder buttons are separate shapes above the body, never part of its outline, even when the reference photo shows them attached: the trigger on top, the bumper below it, with a gap between each other and to the body. | unit |
| FR-003-25 | One layout per set of buttons: similar controllers share a layout only if they have the same buttons; if the buttons differ there is one layout for each, even when the controllers look alike. So the Xbox Series pad (`xbox-series`, with Share and a round d-pad dish) is separate from the Xbox One pad (`xbox`). | unit + manual |
| FR-003-26 | The PlayStation 5 pad (`playstation5`) has its own layout: the PlayStation 4 drawing plus Mute below the PS button, and Create instead of Share. Mute is a decoration: the Linux driver `hid-playstation` does not report it. | unit + manual |

## 5. Design notes
* `crates/gamepad-core/src/layout/`: pure, one file per controller (ADR-0010).
  `Geometry { body: Vec<Cmd>, decorations: Vec<Shape>, elements: Vec<Element> }`,
  `Element { control: Control, shape: Shape }`, in a virtual view box of 480×330.
* `src/views/controller/transform.rs`: pure maths from the view box to the screen.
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
| 2026-12-23 | FR-003-21 added (`LayoutKind::WiiUPro`). | Product owner request, reference photo given: the pad was drawn as a Switch Pro Controller. |
| 2026-12-23 | FR-003-22 added; it details the PS3 drawing of FR-003-15. | Product owner: the drawing resembled the real pad but did not match it (reference photo given). |
| 2026-12-23 | FR-003-22: the shoulder lobes belong to the body outline; L1/R1 are separate shapes above them. | Product owner: keep the shape of the pad, only separate the buttons from it, like in the other layouts. |
| 2026-12-23 | FR-003-23 added (`LayoutKind::JoyConPair`). | Product owner request, reference photo given: the combined pair was drawn as a Switch Pro Controller. |
| 2026-12-23 | FR-003-24 added. | Product owner: write down the existing convention of separate shoulder buttons. |
| 2026-12-23 | FR-003-23: Capture lights up instead of being a decoration, also on the `nintendo` drawing. | Product owner: it worked on the single left Joy-Con only. |
| 2026-12-23 | FR-003-25 added (`LayoutKind::XboxSeries`). | Product owner: Share must work on the pads that have it, and pads with different buttons need separate layouts. |
| 2026-12-23 | FR-003-26 added (`LayoutKind::PlayStation5`); the PS4 layout now says Share, as printed on the pad. | Product owner: apply FR-003-25 to the PS5 pad. |
