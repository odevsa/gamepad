# 002: Input pipeline

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** ADR-0007, BUG-03, BUG-04, BUG-05, BUG-06, BUG-18

## 1. Problem
Every button press, release and axis movement must reach the screen immediately,
never be lost, and be shown as the hardware reports it.

## 2. Scope
**In:** gilrs thread, event conversion, channel, batching, `InputState`, trigger semantics.
**Out:** remapping rules (spec 008), deadzone processing (spec 004).

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| ~~FR-002-01~~ | ~~gilrs default filters are disabled; only dpad-axis-to-button conversion is applied.~~ Replaced by FR-002-13. | – |
| FR-002-02 | The backend thread blocks on input (no sleep-polling). | code review |
| FR-002-03 | No input event is ever dropped between backend and `AppState` (unbounded channel). | code review + unit (batch drain) |
| FR-002-04 | The presentation drains all pending events, applies them in order, then notifies once. | unit (`apply_batch`) |
| FR-002-05 | Core uses its own `Button` and `Axis` enums. Bumpers are `LeftBumper`/`RightBumper`; analog triggers are `LeftTrigger`/`RightTrigger` (no gilrs naming leaks into core). | unit (infra conversion table) |
| FR-002-06 | Trigger value ∈ [0,1]: the analog button value when the device reports it; otherwise the trigger axis mapped from [-1,1] to [0,1]. Rest = 0 in both cases. | unit |
| FR-002-07 | Stick axes ∈ [-1,1], Y positive = up. Values outside are clamped. | unit |
| FR-002-08 | A button is *pressed* when its value ≥ 0.5 (digital buttons report 0/1). | unit |
| FR-002-09 | `InputState` stores values in fixed arrays indexed by enum (no hashing, no allocation per event). | code review |
| FR-002-10 | Unknown buttons/axes are ignored, not mapped heuristically. | unit |
| FR-002-11 | Each device tracks an input report rate (events per second over the last complete 1 s window of activity). | unit (`RateMeter`) |
| FR-002-12 | The last 200 discrete events (connect, disconnect, press, release) are kept in an event log per app, newest first. Axis motion is not logged. | unit (`EventLog`) |
| FR-002-13 | No gilrs filter is applied. A d-pad reported as a hat axis is converted to its two opposite buttons from the axis value alone: centring releases both, flipping releases the opposite one. | unit (infra conversion) |
| FR-002-14 | An unrecognised device (FR-008-12) also carries its *raw controls*: every axis and button the OS declares for it, with the current values, known on connection and before any input. Axes are in [-1,1] exactly as the hardware reports them (no Y inversion), a hat counts as two axes. | unit (`raw`) + manual |
| FR-002-15 | Raw controls are numbered from 1. On Linux buttons follow the joystick (HID/SDL) order, axes the kernel order. A control the OS did not declare up front is added on its first event, in code order. | unit |
| FR-002-16 | The event log of an unrecognised device records the raw button number, not the logical button. | unit |

## 4. Acceptance criteria
```gherkin
Scenario: Fast tapping never sticks
  Given 10 000 press/release pairs are queued before the UI drains
  When the UI drains the channel
  Then every button ends released and exactly one notify happened

Scenario: Analog trigger
  Given a pad that reports LeftTrigger2 = 0.37 as a button value
  Then trigger(Left) = 0.37 and the Tester shows 37 %
```

## 5. Design notes
Raw controls (`gamepad_core::raw::RawControls`) are keyed by the platform event code
and sent by infra as `InputEvent::RawControls` right after `Connected`. gilrs does not
expose what a device declares, so Linux asks the kernel through evdev. Windows and
macOS start from the controls gilrs could map; the others appear when first used, so
there the numbers settle only after every control was used once.

```rust
// gamepad-core
pub enum InputEvent {
    Connected { id: DeviceId, info: DeviceInfo },
    Disconnected { id: DeviceId },
    Button { id: DeviceId, button: Button, value: f32, at: Timestamp },
    Axis   { id: DeviceId, axis: Axis,   value: f32, at: Timestamp },
    Power  { id: DeviceId, power: PowerState },
}
pub struct InputState { buttons: [f32; Button::COUNT], axes: [f32; Axis::COUNT], trigger_source: [TriggerSource; 2] }
```
`Timestamp` is milliseconds since backend start (monotonic), supplied by infra so
core stays clock-free.

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-21 | FR-002-02 clarified: the thread blocks in `next_event_blocking(50 ms)`; the timeout only bounds rumble-command latency. | gilrs cannot be woken by another thread. |
| 2026-12-21 | FR-002-11: rate counts distinct report timestamps (one per HID report), not individual axis events. | A diagonal stick move emits two events per report. |
| 2026-12-22 | FR-002-01 replaced by FR-002-13. | gilrs' `axis_dpad_to_button` filter reads its own button state, which is not updated when it runs outside gilrs, so d-pad releases were never emitted. |
| 2026-12-22 | FR-002-14 to FR-002-16 added. FR-002-10 still holds for logical buttons and axes. | Product owner: DIY controllers (ESP32, Arduino Pro Micro) have more controls than a gamepad, and they were dropped. |
