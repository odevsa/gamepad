---
name: add-theme
description: Add a new colour theme to gamepad-theme. Use when the user asks for a new theme or palette.
---

# Add a theme

1. Get the official palette of the theme (cite the source URL in a comment).
2. Add a `ThemeId` variant in `crates/gamepad-theme/src/lib.rs`, extend `ALL`,
   `key()` (stable serde id, kebab-case) and `is_dark()`.
3. Create `crates/gamepad-theme/src/themes/<name>.rs` returning a full `Palette`
   (every token is mandatory). Map the theme's semantic colours to our tokens:
   background/surface/raised from its base shades, accent from its brand colour,
   `face_*` from its green/red/blue/yellow.
4. Register it in `themes/mod.rs` (`palette(id)`).
5. Add a `TextKey::Theme<Name>` translation (skill `add-translation-key`).
6. `just test-core`: contrast tests (FR-005-05) must pass for the new palette; tune
   colours, never weaken the test.
