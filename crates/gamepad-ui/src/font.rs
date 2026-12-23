//! The UI font: one embedded family plus installed CJK fonts (FR-010-07).

use crate::assets::FONT_FAMILY;
use gpui::{App, Font, FontFallbacks, Global, font};

/// Installed families that cover one CJK writing system, on Linux, Windows and
/// macOS. Families that are not installed are ignored by the text system.
struct Script {
    language: &'static str,
    families: &'static [&'static str],
}

/// The embedded font has no CJK glyphs, and Han characters are drawn differently in
/// each region, so the active language decides which family is tried first.
const SCRIPTS: [Script; 4] = [
    Script {
        language: "ja",
        families: &[
            "Noto Sans CJK JP",
            "Noto Sans JP",
            "Yu Gothic UI",
            "Hiragino Sans",
        ],
    },
    Script {
        language: "ko",
        families: &[
            "Noto Sans CJK KR",
            "Noto Sans KR",
            "Malgun Gothic",
            "Apple SD Gothic Neo",
        ],
    },
    Script {
        language: "zh",
        families: &[
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Microsoft YaHei UI",
            "PingFang SC",
        ],
    },
    Script {
        language: "zh-TW",
        families: &[
            "Noto Sans CJK TC",
            "Noto Sans TC",
            "Microsoft JhengHei UI",
            "PingFang TC",
        ],
    },
];

/// CJK families to try after the embedded font, those of `language` (BCP-47) first.
fn fallback_families(language: &str) -> Vec<String> {
    let (first, rest): (Vec<_>, Vec<_>) = SCRIPTS.iter().partition(|s| s.language == language);
    first
        .into_iter()
        .chain(rest)
        .flat_map(|s| s.families)
        .map(|f| (*f).to_owned())
        .collect()
}

/// The active UI font, stored as a gpui global.
struct UiFont(Font);

impl Global for UiFont {}

fn build(language: &str) -> Font {
    Font {
        fallbacks: Some(FontFallbacks::from_fonts(fallback_families(language))),
        ..font(FONT_FAMILY)
    }
}

/// Selects the font fallbacks for the UI language (a BCP-47 code).
pub fn set_language(language: &str, cx: &mut App) {
    cx.set_global(UiFont(build(language)));
}

/// The font for a root element: `div().font(ui_font(cx))`. Children inherit it.
pub fn ui_font(cx: &App) -> Font {
    cx.try_global::<UiFont>()
        .map_or_else(|| build(""), |f| f.0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_language_families_come_first() {
        // FR-010-07
        for script in &SCRIPTS {
            let families = fallback_families(script.language);
            assert_eq!(families[..script.families.len()], *script.families);
        }
    }

    #[test]
    fn every_script_is_covered_in_every_language() {
        // FR-010-07: the selector lists all native names whatever the UI language.
        let total: usize = SCRIPTS.iter().map(|s| s.families.len()).sum();
        for language in ["en", "ja", "ko", "zh", "zh-TW", ""] {
            assert_eq!(fallback_families(language).len(), total, "{language}");
        }
    }
}
