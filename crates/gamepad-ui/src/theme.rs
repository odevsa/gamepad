//! Bridge between pure `gamepad-theme` palettes and gpui (FR-005-06).
//! The only file of this crate allowed to convert colour literals.

use gamepad_theme::{Metrics, PaletteOf, Rgba, ThemeId};
use gpui::{App, FontFeatures, Global, Hsla};
use std::sync::Arc;

/// Theme tokens as gpui colours.
pub type Colors = PaletteOf<Hsla>;

/// The active theme, stored as a gpui global.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Which theme this is.
    pub id: ThemeId,
    /// Colour tokens.
    pub colors: Colors,
    /// Shape tokens.
    pub metrics: Metrics,
}

impl Global for Theme {}

impl Theme {
    /// Builds the gpui theme for `id`.
    pub fn new(id: ThemeId) -> Self {
        Self {
            id,
            colors: id.palette().map(to_hsla),
            metrics: Metrics::DEFAULT,
        }
    }

    /// Installs or replaces the active theme and refreshes every window (FR-005-06).
    pub fn apply(id: ThemeId, cx: &mut App) {
        if cx.try_global::<Theme>().is_some_and(|t| t.id == id) {
            return;
        }
        cx.set_global(Theme::new(id));
        cx.refresh_windows();
    }
}

/// Access to the active theme from any gpui context.
pub trait ActiveTheme {
    /// The active theme (Light if none installed yet).
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        static FALLBACK: std::sync::LazyLock<Theme> =
            std::sync::LazyLock::new(|| Theme::new(ThemeId::Light));
        self.try_global::<Theme>().unwrap_or(&FALLBACK)
    }
}

/// Converts a pure colour to gpui.
pub fn to_hsla(c: Rgba) -> Hsla {
    let [r, g, b, a] = c.to_f32();
    gpui::Rgba { r, g, b, a }.into()
}

/// Font features for numeric readouts: tabular figures so values don't jitter.
pub fn tabular_numbers() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_preserves_channels() {
        // FR-010-06
        let h = to_hsla(Rgba::hex(0xff0000));
        let rgba: gpui::Rgba = h.into();
        assert!((rgba.r - 1.0).abs() < 1e-3 && rgba.g.abs() < 1e-3 && (rgba.a - 1.0).abs() < 1e-3);
    }

    #[test]
    fn every_theme_converts() {
        // FR-005-04
        for id in ThemeId::ALL {
            let t = Theme::new(id);
            assert!(t.colors.text.a > 0.99);
        }
    }
}
