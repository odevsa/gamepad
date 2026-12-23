# Reference Project Analysis

> Snapshot of the legacy implementation in `reference/` (iced 0.13 + gilrs 0.10).
> `reference/` is **read-only**: it exists only as a behavioural reference. Every
> item below has an ID that specs and commits may cite (`REF-xx`, `BUG-xx`).

## 1. What the legacy app does (feature inventory)

| ID     | Feature                                                                 | Kept? | Spec |
|--------|-------------------------------------------------------------------------|-------|------|
| REF-01 | Sidebar listing connected gamepads, auto-selects the first one          | Yes, improved | [001](specs/001-device-discovery.md) |
| REF-02 | Hot-plug: connect/disconnect updates list, re-selects on removal        | Yes   | [001](specs/001-device-discovery.md) |
| REF-03 | "Control" tab: canvas drawing of a controller with live buttons/axes    | Yes, redesigned as line-art per layout | [003](specs/003-controller-visualization.md) |
| REF-04 | "Calibration" tab: per-axis raw/calibrated value, deadzone, re-center   | Replaced by Diagnostics | [004](specs/004-diagnostics.md) |
| REF-05 | Per-device JSON mapping files (`mappings/*.json`) matched by name       | Replaced by SDL DB + layout JSON | [008](specs/008-layouts-and-mappings.md) |
| REF-06 | Light/dark theme from OS at startup                                     | Yes, extended (4 themes, live follow) | [005](specs/005-theming.md) |
| REF-07 | Empty state "Connect a USB or Bluetooth device to start"                | Yes, redesigned | [003](specs/003-controller-visualization.md) |
| REF-08 | Packaging: `.tar.xz`, `.deb`, `AppImage` via GitHub Actions + `act`     | Yes, + Windows/macOS (pattern from `../mesh`) | [011](specs/011-packaging-and-release.md) |
| REF-09 | Desktop entry + icon                                                    | Yes   | [011](specs/011-packaging-and-release.md) |
| REF-10 | `make version X.Y.Z` bumps version                                      | Yes (`just version`) | [011](specs/011-packaging-and-release.md) |

## 2. Bugs and defects found

| ID     | Defect | Root cause (file) | Resolution |
|--------|--------|-------------------|------------|
| BUG-01 | Mappings never load when installed (.deb/AppImage) | `load_mappings_from_dir("mappings")` is relative to CWD (`subscription.rs`) | Embedded defaults + user dir under OS config dir ([008]) |
| BUG-02 | `xbox_wireless_controller copy.json` loaded as a valid mapping | Every file in the dir is parsed, no extension/schema check | Single versioned file with schema validation ([008]) |
| BUG-03 | Analog triggers show only 0 % or 100 % on most pads | gilrs reports LT/RT as `Button::LeftTrigger2` with analog value; UI reads axis `LeftZ` and uses the button only as boolean (`gamepad_view.rs`) | Trigger value = analog button value, axis fallback ([002]) |
| BUG-04 | Trigger at rest shows 50 % on devices reporting `0..1` | `normalize_trigger` assumes `-1..1` | Normalisation decided by the input pipeline, not the view ([002]) |
| BUG-05 | Buttons may stay "stuck" pressed | `try_send` on a bounded channel silently drops events when full, including releases | Unbounded channel + batched draining, never drop ([002]) |
| BUG-06 | High latency / CPU | `sleep(8ms)` polling loop; one message and one full canvas rebuild per event | Blocking read thread, batch per frame, notify once ([002], NFR-PERF) |
| BUG-07 | Wrong axes on some drivers | Evdev code parsed from the `Debug` string; hard-coded heuristics (`3/4/9/10 → RightStick`) conflict between drivers | SDL GameControllerDB via gilrs; no string parsing ([008]) |
| BUG-08 | Deadzone applied to triggers with a centred range | Same `calibrated_axis` for sticks and triggers (`device.rs`) | Trigger deadzone is one-sided ([004]) |
| BUG-09 | Output jumps from 0 to the deadzone value | No rescaling after the deadzone | Rescaled radial deadzone ([004]) |
| BUG-10 | Stick deadzone is square, not circular | Deadzone applied per axis | Radial deadzone on the (x, y) vector ([004]) |
| BUG-11 | Calibration lost on reconnect/restart and does not affect the drawing | State keyed by runtime `GamepadId`, never persisted | Persisted per device GUID ([007], [004]) |
| BUG-12 | "Mode" button renders as a tofu box | Glyph `⏻` missing from the default font | Icons are SVG assets, never font glyphs ([010]) |
| BUG-13 | Mixed languages (calibration in Portuguese, rest in English) | Hard-coded strings | Typed i18n keys, no literals in views ([006]) |
| BUG-14 | Device id shown as `GamepadId(0)` | `format!("{:?}", id)` | Show vendor:product and connection info ([001]) |
| BUG-15 | Xbox face buttons with Nintendo `-`/`+` for Select/Start | Single hard-coded drawing | Labels come from the detected layout ([003]) |
| BUG-16 | Theme does not follow OS changes while running | `dark_light::detect()` called once | Observe window appearance ([005]) |
| BUG-17 | Mapping matched by name substring only | `device_name.contains(matcher)` | Match by vendor/product/GUID first ([008]) |
| BUG-18 | Values shown are not raw | gilrs default filters (jitter + deadzone) enabled | Default filters disabled; only dpad-axis→button kept ([002]) |
| BUG-19 | Trigger fill rounded rect collapses for small values | Corner radius larger than fill height | New drawing clamps radius ([003]) |

## 3. Peculiarities decided with the product owner

| Topic | Decision | ADR |
|-------|----------|-----|
| Mapping format | SDL GameControllerDB (via gilrs) for input remapping + small own JSON only for the visual layout, with a generic fallback | [ADR-0002](architecture/adr/0002-sdl-mappings-and-layout-json.md) |
| Component library | Own crate on top of plain gpui (no gpui-component) | [ADR-0003](architecture/adr/0003-own-component-library.md) |
| Calibration tab | Replaced by a Diagnostics tab (deadzone visualisation, circularity, drift) | [ADR-0004](architecture/adr/0004-diagnostics-replaces-calibration.md) |
| Platforms | Linux + Windows + macOS, following `../mesh` packaging | [ADR-0005](architecture/adr/0005-platforms-and-packaging.md) |

[001]: specs/001-device-discovery.md
[002]: specs/002-input-pipeline.md
[003]: specs/003-controller-visualization.md
[004]: specs/004-diagnostics.md
[005]: specs/005-theming.md
[006]: specs/006-i18n.md
[007]: specs/007-settings-persistence.md
[008]: specs/008-layouts-and-mappings.md
[010]: specs/010-component-library.md
