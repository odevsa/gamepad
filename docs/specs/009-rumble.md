# 009: Rumble test

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** market parity (gamepad-tester, Steam)

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-009-01 | When the selected device supports force feedback, the Tester shows a Rumble card: strong motor slider, weak motor slider (0–100 %), duration presets (250 ms, 1 s, 3 s) and a Test button. | manual |
| ~~FR-009-02~~ | ~~When not supported, the card shows a localised "not supported" note instead of controls.~~ Replaced by FR-009-07. | – |
| FR-009-03 | Test emits `Effect::Rumble { id, strong, weak, duration_ms }`; the backend plays it and drops it after the duration. | unit (reducer) |
| FR-009-04 | Magnitudes map linearly to `u16` (0–65535). | unit |
| FR-009-05 | Starting a new rumble on the same device replaces the previous one. | code review |
| FR-009-06 | Vibration starts right after the click. On Linux a test sends one effect with the full duration, and nothing is sent to the controller while no test runs (ADR-0009). | unit (`rumble`) + manual |
| FR-009-07 | When the selected device does not support force feedback, the Tester shows no Rumble card. | manual |

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-22 | FR-009-06 added. | Vibration started about 5 s after the click over Bluetooth. |
| 2026-12-22 | FR-009-02 replaced by FR-009-07. | Product owner: a card that only says "not supported" is noise; hide it. |
