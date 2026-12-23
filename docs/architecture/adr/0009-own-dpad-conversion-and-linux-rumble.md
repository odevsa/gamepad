# ADR-0009: Own d-pad conversion, and rumble through evdev on Linux

**Status:** Accepted (2026-12-22)

## Context
Two gilrs helpers misbehave the way this app uses them.

**D-pad.** `axis_dpad_to_button` emits a release only if gilrs' own state says the
button is pressed. That state is not updated when the filter runs outside gilrs (as
ADR-0007 does), so d-pad buttons stayed pressed.

**Rumble.** The product owner reported about 5 s between clicking *Test rumble* and the vibration
on an Xbox Wireless Controller over Bluetooth. gilrs' force feedback server uploads
and plays an effect on every open device each 50 ms, from start-up and even when
nothing plays. Each write becomes a Bluetooth report; if the link drains them slower
than they are produced they queue up, and a real test waits behind them.

## Decision
* No gilrs filter is applied. `convert::dpad` derives both opposite buttons from the
  hat axis value alone (FR-002-13).
* On Linux gilrs is built with `with_force_feedback(false)`. A test opens the
  device node, uploads **one** effect with the full duration and plays it once
  (`gamepad-infra::rumble`, crate `evdev`, which has a safe API).
* Windows and macOS keep gilrs' force feedback.
* gilrs still reports whether a device supports force feedback.

## Consequences
* No traffic to the controller unless a test runs; the kernel times the effect.
* One more dependency, on Linux only.
