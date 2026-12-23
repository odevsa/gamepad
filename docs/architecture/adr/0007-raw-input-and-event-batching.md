# ADR-0007: Raw input, unbounded channel, per-frame batching

**Status:** Accepted (2026-12-21); the `axis_dpad_to_button` clause is superseded by [ADR-0009](0009-own-dpad-conversion-and-linux-rumble.md)

## Context
The legacy app polled every 8 ms, dropped events when its bounded channel was full
(stuck buttons), re-rendered per event, and showed values already altered by gilrs'
default jitter/deadzone filters (BUG-05, BUG-06, BUG-18).

## Decision
* gilrs is built with `with_default_filters(false)`; only the `axis_dpad_to_button`
  filter is applied manually. Values shown as "raw" are really raw.
* A dedicated thread blocks on `next_event_blocking(50 ms)`; the timeout only
  exists to service backend commands (rumble), so idle wake-ups are ≤ 20/s.
* The window keeps full frame rate when unfocused (`inactive_frame_interval: None`),
  because users often test a pad while another window has focus.
* Events go through an unbounded channel; the UI task drains everything pending,
  applies it to `AppState`, then notifies once.

## Consequences
* Zero idle CPU, no lost releases, bounded re-render rate.
* Memory can grow only if the UI thread stalls; acceptable (events are tiny).
