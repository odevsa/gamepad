# 001: Device discovery & selection

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** REF-01, REF-02, BUG-14, spec 002, spec 008

## 1. Problem
Users plug in one or more controllers (USB/Bluetooth) and must instantly see them,
pick one, and know what it is (model, layout, connection/battery).

## 2. Scope
**In:** connected-device list, hot-plug, selection rules, device metadata, empty state.
**Out:** pairing Bluetooth devices, firmware info.

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-001-01 | Devices already connected at start-up are listed before the first frame is interactive. | unit: `core::state` (Connected events) + manual |
| FR-001-02 | A `Connected` event for an id already present updates its info instead of duplicating it. | unit |
| FR-001-03 | Devices are listed in connection order. | unit |
| FR-001-04 | When no device is selected and one connects, it becomes selected. | unit |
| FR-001-05 | When the selected device disconnects, selection moves to the next device in the list, else the previous one, else none. | unit |
| FR-001-06 | The user can select any listed device by click or by keyboard (`ctrl-]` next / `ctrl-[` previous). | unit (reducer) + manual |
| FR-001-07 | Each entry shows: display name, layout icon, `VID:PID` as 4-hex-digit pairs (when known), ~~power state (wired / battery % / charging / unknown)~~ (→ FR-001-10, FR-001-11). Runtime ids are never shown. | unit (formatting) + manual |
| FR-001-08 | With zero devices the main area shows an empty state with the controller illustration and a localised hint to connect via USB or Bluetooth. | manual |
| FR-001-09 | Power info is refreshed on connect and at most every 30 s while the device is selected (no timer when the list is empty). | manual |
| FR-001-10 | Each sidebar entry shows an icon with a tooltip telling whether the device is wired or wireless. Bluetooth is always wireless; otherwise a device running on battery is wireless, and one on USB, charging or without a battery is wired. When it cannot be told, no icon is shown. | unit + manual |
| FR-001-11 | The header shows the connection (wired / wireless) and, when known, the battery (% / charging / charged); with neither known it shows "power unknown". A Bluetooth device whose battery the OS does not report is never shown as wired. | unit + manual |
| FR-001-12 | The empty-state illustration is its own neutral drawing, not a layout: every line has the same colour, buttons have no letters or tints, and the shoulder buttons are only a subtle outline peeking out behind the body. | unit (shapes) + manual |
| FR-001-13 | On Linux, a controller that is present but not accessible appears in the list as soon as access is granted, without reopening the app; the other controllers stay in the list and the selection does not change. Nothing is polled for this. Example: `joycond` keeps a Joy-Con closed until the user chooses single (SL + SR) or pair (L + R) use. | unit + manual |

## 4. Acceptance criteria
```gherkin
Scenario: Hot-plug keeps selection stable
  Given devices A and B are connected and B is selected
  When A disconnects
  Then B stays selected and the list shows only B

Scenario: Selected device removed
  Given devices A, B, C and B is selected
  When B disconnects
  Then C is selected

Scenario: Bluetooth controller without battery information
  Given a controller connected over Bluetooth
  And the OS exposes no battery for it
  Then the sidebar shows the wireless icon and the header says "Wireless"
```

## 5. Design notes
* `gamepad_core::device::{DeviceId, DeviceInfo, PowerState}`; `DeviceInfo` carries
  `name`, `vendor_id: Option<u16>`, `product_id: Option<u16>`, `guid: Guid`,
  `layout: LayoutKind`, `bus: Bus`, `power: PowerState`, `ff_supported: bool`.
* `AppState::devices: Vec<Device>` (ordered) is the single list; `selected:
  Option<DeviceId>`.
* `DeviceInfo::connection()` derives wired/wireless from `bus` and `power`; it is not
  stored. `bus` comes from the GUID on Linux only: gilrs hard-codes USB elsewhere.
* Known limit: a 2.4 GHz USB receiver that reports no battery looks like a USB cable.
* Formatting helpers (`format_vid_pid`) live in core so they are testable.

## 7. Traceability
| Requirement | Code | Test |
|-------------|------|------|
| FR-001-01..06 | `crates/gamepad-core/src/state.rs` | `state::tests` |
| FR-001-07 | `crates/gamepad-core/src/device.rs`, `src/views/sidebar.rs` | `device::tests` |
| FR-001-10 | `crates/gamepad-core/src/device.rs`, `crates/gamepad-infra/src/convert.rs`, `src/views/sidebar.rs` | `device::tests`, `convert::tests` |
| FR-001-11 | `crates/gamepad-infra/src/convert.rs`, `src/views/{format,header}.rs` | `convert::tests`, `format::tests` |
| FR-001-12 | `crates/gamepad-core/src/layout/illustration.rs`, `src/views/controller/painter.rs`, `src/views/shell.rs` | `layout::illustration::tests` |
| FR-001-13 | `crates/gamepad-infra/src/late_access.rs` (temporary, ADR-0011) | `late_access::tests` |

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-21 | FR-001-09 → power info is refreshed on connect and every 30 s by the backend thread for all connected devices. | Cheaper and simpler than per-selection timers; no UI timer is involved. |
| 2026-12-22 | FR-001-10 and FR-001-11 added; they replace the power state part of FR-001-07. | Product owner request: Bluetooth pads were shown as "Wired"; the list must tell wired from wireless. |
| 2026-12-22 | FR-001-12 added. | Product owner request: the empty state looked like a specific pad (Xbox colours, L1/R1 labels). |
| 2026-12-23 | FR-001-13 added. | Product owner: single Joy-Cons under `joycond` only appeared after reopening the app. The solution is a workaround for gilrs, to be removed (ADR-0011). |
