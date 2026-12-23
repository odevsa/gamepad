# 007: Settings & persistence

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** BUG-11, spec 004, spec 005, spec 006

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-007-01 | Settings: theme preference, language preference, per-device deadzones (keyed by GUID hex). | unit |
| FR-007-02 | Stored as JSON at `<OS config dir>/gamepad/settings.json` (Linux `~/.config/gamepad`, macOS `~/Library/Application Support/io.github.odevsa.gamepad`, Windows `%APPDATA%\odevsa\gamepad\config`). | unit (temp dir) |
| FR-007-03 | The file has `"version": 1`. Unknown fields are ignored; missing fields take defaults; a corrupt file is renamed to `settings.json.bak` and defaults are used (logged, no crash). | unit |
| FR-007-04 | Writes are atomic (write temp file + rename). | unit |
| FR-007-05 | Saves are debounced: at most one write per 500 ms burst (slider drags). | unit (debouncer) |
| FR-007-06 | Settings UI: a Settings view reachable from the sidebar gear and `ctrl-,`, with Appearance (theme cards with swatches, System option) and Language (select). Escape closes it. | manual |
| FR-007-07 | Settings changes are applied live and persisted. | manual |

## 5. Design notes
* `gamepad_core::settings::Settings` (serde) is the model; `SettingsRepository`
  port in core; `JsonSettingsRepository` in infra.
* The reducer returns `Effect::PersistSettings`; the bin debounces and calls the
  repository on the background executor.

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-21 | FR-007-06: Settings is a full view (not a modal) toggled by the sidebar entry and `ctrl-,`; choosing a device or a tab closes it. | Keeps keyboard navigation simple and avoids modal focus traps. |
