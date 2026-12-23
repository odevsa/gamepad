# ADR-0004: Diagnostics tab replaces Calibration

**Status:** Accepted (2026-12-21)

## Context
The legacy Calibration tab changed values only inside the app (nothing reaches the
OS or games) and had several bugs (BUG-08..BUG-11). Popular testers
(gamepad-tester.com, Steam Input, gamepadla) offer diagnostics instead.

## Decision
Replace Calibration with **Diagnostics**:
* deadzone visualisation: radial with rescaling for sticks, one-sided for triggers,
  raw vs processed values side by side;
* stick circularity test (average error %, polar plot);
* resting drift measurement with a suggested deadzone;
* deadzone preferences persisted per device GUID.

## Consequences
* Users learn something actionable about their hardware.
* The processed value is a preview of what a game with that deadzone would see.
