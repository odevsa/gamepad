# 005: Theming

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** REF-06, BUG-16, NFR-UX-02

## 1. Problem
Users want the app to match their desktop (light/dark) and to pick favourite
palettes. Legacy colours were scattered and detected only at start-up.

## 2. Scope
**In:** the built-in themes of FR-005-09; preference System |
fixed theme; live follow of OS appearance; semantic design tokens.
**Out:** user-defined themes from files (future; the token model must allow it).

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| ~~FR-005-01~~ | ~~`ThemeId` = Light, Dark, Dracula, Catppuccin. `ThemePreference` = System (default) or `Fixed(ThemeId)`.~~ Replaced by FR-005-09. | – |
| FR-005-02 | With System, the effective theme is Light when the OS appearance is light, Dark when dark. | unit (`resolve`) |
| FR-005-03 | OS appearance changes while running are applied immediately without restart. | manual |
| FR-005-04 | Every theme defines the same complete set of semantic tokens (`Palette` struct, no optional fields). | compile-time |
| FR-005-05 | Body text on background and on surface meets contrast ≥ 4.5:1; muted text ≥ 3:1; accent-foreground on accent ≥ 4.5:1. | unit |
| FR-005-06 | Theme change re-renders the whole window in the same frame. | manual |
| FR-005-07 | No colour literal outside `gamepad-theme` (checked by `scripts/check-conventions.sh`). | script |
| FR-005-08 | Face-button identity colours (green/red/blue/yellow for Xbox; per-shape for PlayStation) are tokens of the palette, tuned per theme. | unit (exists) |
| FR-005-09 | `ThemeId` = Light, Dark, Dracula, Catppuccin (Mocha), Tokyo Night, One Dark, Nord, Gruvbox, Monokai, Rosé Pine, Everforest, Solarized Dark, Catppuccin Latte, Solarized Light. `ThemePreference` = System (default) or `Fixed(ThemeId)`. Keys of existing themes never change. | unit |

## 5. Design notes
* `gamepad-theme`: `Rgba(u32)` colour type (pure), `Palette` tokens:
  `background, surface, surface_raised, border, border_strong, text, text_muted,
  text_subtle, accent, accent_hover, accent_fg, success, warning, danger, info,
  focus_ring, overlay, controller_line, controller_fill, controller_idle,
  face_green, face_red, face_blue, face_yellow, face_pink`, plus `Metrics` (radius, spacing).
* `gamepad-ui::theme`: `Theme` global (gpui) holding the active `Palette` converted
  to `Hsla`; `cx.theme()` accessor; updated by the app on preference/appearance change.
* Catppuccin uses the official Mocha palette; Dracula the official spec palette.

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-21 | Face tokens renamed to tints: face_green, face_red, face_blue, face_yellow, face_pink (FR-005-08). | PlayStation square needs pink; tints map per layout in `LayoutKind::face_tint`. |
| 2026-12-22 | FR-005-01 replaced by FR-005-09: ten popular themes added. | Product owner request. |
