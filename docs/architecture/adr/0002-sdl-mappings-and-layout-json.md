# ADR-0002: SDL GameControllerDB for remapping, own JSON for visual layout

**Status:** Accepted (2026-12-21)

## Context
Legacy mappings (`mappings/*.json`) matched devices by name substring and remapped
by Linux evdev codes parsed from a `Debug` string (BUG-01, BUG-02, BUG-07, BUG-17).
They only worked on Linux and only when the app was launched from the repo root.

## Decision
* **Input remapping** uses the market standard SDL GameControllerDB, which gilrs
  embeds and applies natively by device GUID on every OS. Users can add or override
  lines in `<config_dir>/gamepad/gamecontrollerdb.txt`; `SDL_GAMECONTROLLERCONFIG`
  is honoured too.
* **Visual layout** (which drawing and labels to show) is chosen by a small
  versioned JSON, `data/layouts.json`, embedded in the binary. Rules match on
  vendor id, optional product id, and optional name substring. A user file at
  `<config_dir>/gamepad/layouts.json` is merged on top (user rules win).
* When nothing matches the layout is `generic` (the mandatory fallback).

## Consequences
* No per-device remapping code in the project.
* Adding a controller family = one JSON rule (+ geometry if it is a new family).
* The legacy "swap North/West" files are unnecessary: SDL mappings already fix them;
  users with odd firmware add one SDL line.

## Amendment (2026-12-22)
The SDL database is shipped in `data/sdl/` instead of using the copy inside gilrs,
which overrides user lines. `data/gamecontrollerdb_extra.txt` adds controllers missing
upstream. Matching is still by GUID and applied by gilrs (spec 008, FR-008-08 to 10).
