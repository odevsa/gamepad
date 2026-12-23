//! Themes and design tokens (spec 005). Pure data: no gpui, no I/O.
//!
//! The UI never uses colour literals; it reads semantic tokens from a [`Palette`]
//! resolved with [`ThemePreference::resolve`].

mod color;
mod themes;

pub use color::Rgba;
use serde::{Deserialize, Serialize};

/// A built-in theme (FR-005-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    /// Neutral light theme.
    Light,
    /// Neutral dark theme.
    Dark,
    /// Dracula (<https://draculatheme.com/contribute>).
    Dracula,
    /// Catppuccin Mocha (<https://catppuccin.com/palette>).
    Catppuccin,
    /// Tokyo Night (<https://github.com/folke/tokyonight.nvim>).
    TokyoNight,
    /// One Dark (<https://github.com/atom/one-dark-syntax>).
    OneDark,
    /// Nord (<https://www.nordtheme.com/docs/colors-and-palettes>).
    Nord,
    /// Gruvbox (<https://github.com/morhetz/gruvbox>).
    Gruvbox,
    /// Monokai (<https://monokai.pro>).
    Monokai,
    /// Rosé Pine (<https://rosepinetheme.com/palette>).
    RosePine,
    /// Everforest (<https://github.com/sainnhe/everforest>).
    Everforest,
    /// Solarized Dark (<https://ethanschoonover.com/solarized>).
    SolarizedDark,
    /// Catppuccin Latte (<https://catppuccin.com/palette>).
    CatppuccinLatte,
    /// Solarized Light (<https://ethanschoonover.com/solarized>).
    SolarizedLight,
}

impl ThemeId {
    /// Every built-in theme in selector order.
    pub const ALL: [ThemeId; 14] = [
        ThemeId::Light,
        ThemeId::Dark,
        ThemeId::Dracula,
        ThemeId::Catppuccin,
        ThemeId::TokyoNight,
        ThemeId::OneDark,
        ThemeId::Nord,
        ThemeId::Gruvbox,
        ThemeId::Monokai,
        ThemeId::RosePine,
        ThemeId::Everforest,
        ThemeId::SolarizedDark,
        ThemeId::CatppuccinLatte,
        ThemeId::SolarizedLight,
    ];

    /// Whether the theme has a dark background.
    pub const fn is_dark(self) -> bool {
        !matches!(
            self,
            ThemeId::Light | ThemeId::CatppuccinLatte | ThemeId::SolarizedLight
        )
    }

    /// Stable key used in settings files.
    pub const fn key(self) -> &'static str {
        match self {
            ThemeId::Light => "light",
            ThemeId::Dark => "dark",
            ThemeId::Dracula => "dracula",
            ThemeId::Catppuccin => "catppuccin",
            ThemeId::TokyoNight => "tokyo-night",
            ThemeId::OneDark => "one-dark",
            ThemeId::Nord => "nord",
            ThemeId::Gruvbox => "gruvbox",
            ThemeId::Monokai => "monokai",
            ThemeId::RosePine => "rose-pine",
            ThemeId::Everforest => "everforest",
            ThemeId::SolarizedDark => "solarized-dark",
            ThemeId::CatppuccinLatte => "catppuccin-latte",
            ThemeId::SolarizedLight => "solarized-light",
        }
    }

    /// Parses [`ThemeId::key`].
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    /// The complete palette of this theme.
    pub fn palette(self) -> Palette {
        themes::palette(self)
    }
}

/// Light/dark appearance reported by the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SystemAppearance {
    /// Light mode.
    #[default]
    Light,
    /// Dark mode.
    Dark,
}

/// What the user chose in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum ThemePreference {
    /// Follow the OS light/dark appearance (default).
    #[default]
    System,
    /// Always use this theme.
    Fixed(ThemeId),
}

impl ThemePreference {
    /// Effective theme for the current OS appearance (FR-005-02).
    pub const fn resolve(self, appearance: SystemAppearance) -> ThemeId {
        match (self, appearance) {
            (ThemePreference::Fixed(id), _) => id,
            (ThemePreference::System, SystemAppearance::Light) => ThemeId::Light,
            (ThemePreference::System, SystemAppearance::Dark) => ThemeId::Dark,
        }
    }
}

impl From<ThemePreference> for String {
    fn from(value: ThemePreference) -> Self {
        match value {
            ThemePreference::System => "system".to_owned(),
            ThemePreference::Fixed(id) => id.key().to_owned(),
        }
    }
}

impl TryFrom<String> for ThemePreference {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value == "system" {
            return Ok(ThemePreference::System);
        }
        ThemeId::from_key(&value)
            .map(ThemePreference::Fixed)
            .ok_or_else(|| format!("unknown theme `{value}`"))
    }
}

/// Semantic colour tokens, generic over the colour type so UI layers can derive
/// their own representation with [`PaletteOf::map`] without re-listing tokens
/// (single source of truth). Every theme defines every token (FR-005-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteOf<C> {
    /// Window background (behind panels).
    pub background: C,
    /// Panels, cards, sidebar.
    pub surface: C,
    /// Elevated or hovered elements on a surface (chips, inputs, menus).
    pub surface_raised: C,
    /// Hairline borders and dividers.
    pub border: C,
    /// Emphasised borders (inputs, focused outlines).
    pub border_strong: C,
    /// Body text.
    pub text: C,
    /// Secondary text.
    pub text_muted: C,
    /// Tertiary text, placeholders, decorative labels.
    pub text_subtle: C,
    /// Brand / active-input colour.
    pub accent: C,
    /// Accent on hover.
    pub accent_hover: C,
    /// Translucent accent for selected backgrounds.
    pub accent_soft: C,
    /// Text/icons on top of `accent`.
    pub accent_fg: C,
    /// Positive status.
    pub success: C,
    /// Warning status.
    pub warning: C,
    /// Destructive / error.
    pub danger: C,
    /// Informational.
    pub info: C,
    /// Keyboard focus ring.
    pub focus_ring: C,
    /// Modal backdrop.
    pub overlay: C,
    /// Drop shadow colour.
    pub shadow: C,
    /// Controller drawing outlines.
    pub controller_line: C,
    /// Controller body fill.
    pub controller_fill: C,
    /// Face-button identity tint: green (Xbox A, PlayStation triangle).
    pub face_green: C,
    /// Face-button identity tint: red (Xbox B, PlayStation circle, Nintendo A).
    pub face_red: C,
    /// Face-button identity tint: blue (Xbox X, PlayStation cross, Nintendo X).
    pub face_blue: C,
    /// Face-button identity tint: yellow (Xbox Y, Nintendo B).
    pub face_yellow: C,
    /// Face-button identity tint: pink (PlayStation square).
    pub face_pink: C,
}

/// Palette of theme colours.
pub type Palette = PaletteOf<Rgba>;

impl<C: Copy> PaletteOf<C> {
    /// Converts every token with `f`.
    pub fn map<D>(&self, f: impl Fn(C) -> D) -> PaletteOf<D> {
        PaletteOf {
            background: f(self.background),
            surface: f(self.surface),
            surface_raised: f(self.surface_raised),
            border: f(self.border),
            border_strong: f(self.border_strong),
            text: f(self.text),
            text_muted: f(self.text_muted),
            text_subtle: f(self.text_subtle),
            accent: f(self.accent),
            accent_hover: f(self.accent_hover),
            accent_soft: f(self.accent_soft),
            accent_fg: f(self.accent_fg),
            success: f(self.success),
            warning: f(self.warning),
            danger: f(self.danger),
            info: f(self.info),
            focus_ring: f(self.focus_ring),
            overlay: f(self.overlay),
            shadow: f(self.shadow),
            controller_line: f(self.controller_line),
            controller_fill: f(self.controller_fill),
            face_green: f(self.face_green),
            face_red: f(self.face_red),
            face_blue: f(self.face_blue),
            face_yellow: f(self.face_yellow),
            face_pink: f(self.face_pink),
        }
    }
}

/// Shape and spacing tokens shared by every theme (4 px grid).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Small radius (chips, inputs).
    pub radius_sm: f32,
    /// Medium radius (buttons, list items).
    pub radius_md: f32,
    /// Large radius (cards, panels).
    pub radius_lg: f32,
    /// Sidebar width.
    pub sidebar_width: f32,
    /// Controller line width in px at scale 1.
    pub controller_stroke: f32,
}

impl Metrics {
    /// The single metrics set of the app.
    pub const DEFAULT: Metrics = Metrics {
        radius_sm: 6.0,
        radius_md: 8.0,
        radius_lg: 12.0,
        sidebar_width: 248.0,
        controller_stroke: 2.0,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_follows_os_appearance() {
        // FR-005-02
        assert_eq!(
            ThemePreference::System.resolve(SystemAppearance::Light),
            ThemeId::Light
        );
        assert_eq!(
            ThemePreference::System.resolve(SystemAppearance::Dark),
            ThemeId::Dark
        );
    }

    #[test]
    fn fixed_theme_ignores_os() {
        // FR-005-09
        for id in ThemeId::ALL {
            for appearance in [SystemAppearance::Light, SystemAppearance::Dark] {
                assert_eq!(ThemePreference::Fixed(id).resolve(appearance), id);
            }
        }
    }

    #[test]
    fn preference_round_trips_through_json() {
        // FR-005-09
        let mut prefs = vec![ThemePreference::System];
        prefs.extend(ThemeId::ALL.map(ThemePreference::Fixed));
        for pref in prefs {
            let json = serde_json::to_string(&pref).unwrap();
            assert_eq!(
                serde_json::from_str::<ThemePreference>(&json).unwrap(),
                pref
            );
        }
        assert!(serde_json::from_str::<ThemePreference>("\"solarized\"").is_err());
    }

    #[test]
    fn keys_round_trip() {
        // FR-005-09
        for id in ThemeId::ALL {
            assert_eq!(ThemeId::from_key(id.key()), Some(id));
        }
    }

    fn assert_contrast(name: &str, id: ThemeId, fg: Rgba, bg: Rgba, min: f32) {
        let ratio = fg.contrast(bg);
        assert!(ratio >= min, "{id:?}: {name} contrast {ratio:.2} < {min}");
    }

    #[test]
    fn palettes_meet_contrast_requirements() {
        // FR-005-05, NFR-UX-02
        for id in ThemeId::ALL {
            let p = id.palette();
            for (bg_name, bg) in [
                ("background", p.background),
                ("surface", p.surface),
                ("surface_raised", p.surface_raised),
            ] {
                assert_contrast(&format!("text/{bg_name}"), id, p.text, bg, 4.5);
                assert_contrast(&format!("text_muted/{bg_name}"), id, p.text_muted, bg, 3.0);
            }
            assert_contrast("accent_fg/accent", id, p.accent_fg, p.accent, 4.5);
            assert_contrast("accent/surface", id, p.accent, p.surface, 3.0);
            assert_contrast(
                "controller_line/surface",
                id,
                p.controller_line,
                p.surface,
                3.0,
            );
        }
    }

    #[test]
    fn dark_flag_matches_background_luminance() {
        // FR-005-04
        for id in ThemeId::ALL {
            let dark = id.palette().background.luminance() < 0.2;
            assert_eq!(dark, id.is_dark(), "{id:?}");
        }
    }

    #[test]
    fn face_colours_are_distinct() {
        // FR-005-08
        for id in ThemeId::ALL {
            let p = id.palette();
            let faces = [
                p.face_green,
                p.face_red,
                p.face_blue,
                p.face_yellow,
                p.face_pink,
            ];
            for (i, a) in faces.iter().enumerate() {
                for b in &faces[i + 1..] {
                    assert_ne!(a, b, "{id:?}");
                }
            }
        }
    }
}
