# 004: Diagnostics

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** ADR-0004, REF-04, BUG-08..BUG-11

## 1. Problem
Users want to know whether a stick drifts, how round its range is, and what
deadzone to use, with feedback they can trust.

## 2. Scope
**In:** per-stick and per-trigger deadzone preview, circularity test, drift metric,
suggested deadzone, persistence per device.
**Out:** writing calibration to the OS or the device.

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-004-01 | Stick deadzone is radial on the (x,y) vector: magnitude ≤ inner → (0,0); otherwise magnitude is rescaled linearly from [inner, outer] to [0,1], direction preserved, clamped to 1. | unit |
| FR-004-02 | Trigger deadzone is one-sided: value ≤ inner → 0; else rescaled from [inner, outer] to [0,1]. | unit |
| FR-004-03 | Ranges: inner ∈ [0, 0.5], outer ∈ [0.5, 1.0], with outer − inner ≥ 0.1 enforced by the reducer. Defaults: sticks inner 0.05, triggers inner 0.02, outer 1.0. | unit |
| FR-004-04 | Each stick shows a square plot with the deadzone circle, raw dot, processed dot and the circularity trace. | manual |
| FR-004-05 | Circularity: the plane is split in 72 sectors; each sector keeps the max raw magnitude seen. Error % = mean(|r − 1|) × 100 over visited sectors; shown only when ≥ 90 % of sectors are visited, otherwise the coverage % is shown. | unit |
| FR-004-06 | Circularity data can be reset per stick. | unit |
| FR-004-07 | Drift = current raw magnitude while the stick is not being moved; status *OK* if ≤ inner deadzone, *Drift* otherwise. | unit |
| FR-004-08 | "Suggest" sets inner = clamp(ceil((drift × 1.25 + 0.02) × 100) / 100, 0, 0.5). | unit |
| FR-004-09 | Deadzone settings are keyed by device GUID and persisted (spec 007); a reconnecting device restores them. | unit |
| FR-004-10 | "Reset" restores defaults for one control; "Reset all" for the device. | unit |
| FR-004-11 | The deadzone "Reset" is in the Deadzone section, next to the sliders it restores, not in the card header. | manual |
| FR-004-12 | No text, badge or button of a diagnostics card is cut off, in any language, from an 800 px wide window up. | manual |

## 5. Design notes
`gamepad_core::diagnostics::{StickDeadzone, TriggerDeadzone, CircularityTracker,
drift_status, suggest_deadzone}`. All pure `f32` math, no allocation after
construction (`[f32; 72]`).


## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-22 | FR-004-11 and FR-004-12 added. | Product owner: it was unclear what the header Reset restored, and card content was cut off. |
