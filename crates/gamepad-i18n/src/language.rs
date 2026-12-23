//! Supported languages and OS locale detection (spec 006).

use serde::{Deserialize, Serialize};

/// A supported UI language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    /// English (fallback).
    #[serde(rename = "en")]
    En,
    /// Spanish.
    #[serde(rename = "es")]
    Es,
    /// Brazilian Portuguese.
    #[serde(rename = "pt-BR", alias = "pt_BR", alias = "pt")]
    PtBr,
    /// German.
    #[serde(rename = "de")]
    De,
    /// French.
    #[serde(rename = "fr")]
    Fr,
    /// Italian.
    #[serde(rename = "it")]
    It,
    /// Japanese.
    #[serde(rename = "ja")]
    Ja,
    /// Korean.
    #[serde(rename = "ko")]
    Ko,
    /// Dutch.
    #[serde(rename = "nl")]
    Nl,
    /// Polish.
    #[serde(rename = "pl")]
    Pl,
    /// Russian.
    #[serde(rename = "ru")]
    Ru,
    /// Turkish.
    #[serde(rename = "tr")]
    Tr,
    /// Simplified Chinese.
    #[serde(rename = "zh", alias = "zh-CN")]
    Zh,
    /// Traditional Chinese (Taiwan).
    #[serde(rename = "zh-TW", alias = "zh_TW")]
    ZhTw,
}

impl Language {
    /// Every supported language, in selector order: English, then by code.
    pub const ALL: [Language; 14] = [
        Language::En,
        Language::De,
        Language::Es,
        Language::Fr,
        Language::It,
        Language::Ja,
        Language::Ko,
        Language::Nl,
        Language::Pl,
        Language::PtBr,
        Language::Ru,
        Language::Tr,
        Language::Zh,
        Language::ZhTw,
    ];

    /// Fallback when nothing matches (FR-006-09).
    pub const FALLBACK: Language = Language::En;

    /// BCP-47 code.
    pub const fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Es => "es",
            Language::PtBr => "pt-BR",
            Language::De => "de",
            Language::Fr => "fr",
            Language::It => "it",
            Language::Ja => "ja",
            Language::Ko => "ko",
            Language::Nl => "nl",
            Language::Pl => "pl",
            Language::Ru => "ru",
            Language::Tr => "tr",
            Language::Zh => "zh",
            Language::ZhTw => "zh-TW",
        }
    }

    /// Name of the language in itself (FR-006-11).
    pub const fn native_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Es => "Español",
            Language::PtBr => "Português (Brasil)",
            Language::De => "Deutsch",
            Language::Fr => "Français",
            Language::It => "Italiano",
            Language::Ja => "日本語",
            Language::Ko => "한국어",
            Language::Nl => "Nederlands",
            Language::Pl => "Polski",
            Language::Ru => "Русский",
            Language::Tr => "Türkçe",
            Language::Zh => "简体中文",
            Language::ZhTw => "繁體中文",
        }
    }

    /// Parses a BCP-47 code as produced by [`Language::code`].
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(code))
    }

    /// Best supported language for an OS locale such as `pt_BR.UTF-8`, `es-MX` or
    /// `en` (FR-006-10): script or region first, then language only, else `None`.
    pub fn detect(locale: &str) -> Option<Self> {
        let normalized = locale
            .split(['.', '@'])
            .next()
            .unwrap_or_default()
            .replace('_', "-")
            .to_ascii_lowercase();
        let mut subtags = normalized.split('-');
        let lang = subtags.next().unwrap_or_default();
        match lang {
            "en" => Some(Language::En),
            "es" => Some(Language::Es),
            // Only Brazilian Portuguese is available; it is the closest match for pt-*.
            "pt" => Some(Language::PtBr),
            // Chinese is the only language with two variants. An explicit script wins
            // over the region; Hong Kong and Macau also write Traditional.
            "zh" => {
                let mut variant = Language::Zh;
                for subtag in subtags {
                    match subtag {
                        "hans" => return Some(Language::Zh),
                        "hant" => return Some(Language::ZhTw),
                        "tw" | "hk" | "mo" => variant = Language::ZhTw,
                        _ => {}
                    }
                }
                Some(variant)
            }
            "de" => Some(Language::De),
            "fr" => Some(Language::Fr),
            "it" => Some(Language::It),
            "ja" => Some(Language::Ja),
            "ko" => Some(Language::Ko),
            "nl" => Some(Language::Nl),
            "pl" => Some(Language::Pl),
            "ru" => Some(Language::Ru),
            "tr" => Some(Language::Tr),
            _ => None,
        }
    }
}

/// What the user chose in Settings (FR-006-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum LanguagePreference {
    /// Follow the operating system (default).
    #[default]
    System,
    /// A fixed language.
    Fixed(Language),
}

impl LanguagePreference {
    /// The effective language given the OS locale.
    pub fn resolve(self, os_locale: Option<&str>) -> Language {
        match self {
            LanguagePreference::Fixed(lang) => lang,
            LanguagePreference::System => os_locale
                .and_then(Language::detect)
                .unwrap_or(Language::FALLBACK),
        }
    }
}

impl From<LanguagePreference> for String {
    fn from(value: LanguagePreference) -> Self {
        match value {
            LanguagePreference::System => "system".to_owned(),
            LanguagePreference::Fixed(lang) => lang.code().to_owned(),
        }
    }
}

impl TryFrom<String> for LanguagePreference {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.eq_ignore_ascii_case("system") {
            return Ok(LanguagePreference::System);
        }
        Language::from_code(&value)
            .map(LanguagePreference::Fixed)
            .ok_or_else(|| format!("unsupported language `{value}`"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_posix_and_bcp47_locales() {
        // FR-006-10
        let cases = [
            ("pt_BR.UTF-8", Some(Language::PtBr)),
            ("pt-BR", Some(Language::PtBr)),
            ("pt_PT", Some(Language::PtBr)),
            ("pt", Some(Language::PtBr)),
            ("es-MX", Some(Language::Es)),
            ("es_ES.UTF-8@euro", Some(Language::Es)),
            ("en_US.UTF-8", Some(Language::En)),
            ("en", Some(Language::En)),
            ("EN-gb", Some(Language::En)),
            ("de_AT.UTF-8", Some(Language::De)),
            ("de-AT", Some(Language::De)),
            ("de", Some(Language::De)),
            ("fr_CA.UTF-8", Some(Language::Fr)),
            ("fr-CA", Some(Language::Fr)),
            ("fr", Some(Language::Fr)),
            ("it_IT.UTF-8", Some(Language::It)),
            ("it-IT", Some(Language::It)),
            ("it", Some(Language::It)),
            ("ja_JP.UTF-8", Some(Language::Ja)),
            ("ja-JP", Some(Language::Ja)),
            ("ja", Some(Language::Ja)),
            ("ko_KR.UTF-8", Some(Language::Ko)),
            ("ko-KR", Some(Language::Ko)),
            ("ko", Some(Language::Ko)),
            ("nl_BE.UTF-8", Some(Language::Nl)),
            ("nl-BE", Some(Language::Nl)),
            ("nl", Some(Language::Nl)),
            ("pl_PL.UTF-8", Some(Language::Pl)),
            ("pl-PL", Some(Language::Pl)),
            ("pl", Some(Language::Pl)),
            ("ru_RU.UTF-8", Some(Language::Ru)),
            ("ru-RU", Some(Language::Ru)),
            ("ru", Some(Language::Ru)),
            ("tr_TR.UTF-8", Some(Language::Tr)),
            ("tr-TR", Some(Language::Tr)),
            ("tr", Some(Language::Tr)),
            ("zh", Some(Language::Zh)),
            ("zh_CN.UTF-8", Some(Language::Zh)),
            ("zh-SG", Some(Language::Zh)),
            ("zh-Hans-CN", Some(Language::Zh)),
            ("zh-Hans-HK", Some(Language::Zh)),
            ("zh_TW.UTF-8", Some(Language::ZhTw)),
            ("zh-TW", Some(Language::ZhTw)),
            ("zh_HK", Some(Language::ZhTw)),
            ("zh-MO", Some(Language::ZhTw)),
            ("zh-Hant", Some(Language::ZhTw)),
            ("zh-Hant-TW", Some(Language::ZhTw)),
            ("sv_SE", None),
            ("C", None),
            ("POSIX", None),
            ("", None),
        ];
        for (locale, expected) in cases {
            assert_eq!(Language::detect(locale), expected, "{locale}");
        }
    }

    #[test]
    fn system_preference_falls_back_to_english() {
        // FR-006-09, FR-006-02
        assert_eq!(
            LanguagePreference::System.resolve(Some("sv_SE")),
            Language::En
        );
        assert_eq!(LanguagePreference::System.resolve(None), Language::En);
        assert_eq!(
            LanguagePreference::System.resolve(Some("es_AR")),
            Language::Es
        );
    }

    #[test]
    fn fixed_preference_ignores_os() {
        // FR-006-02
        let pref = LanguagePreference::Fixed(Language::Es);
        assert_eq!(pref.resolve(Some("pt_BR")), Language::Es);
    }

    #[test]
    fn preference_round_trips_through_json() {
        // FR-006-02
        let fixed = Language::ALL.map(LanguagePreference::Fixed);
        for pref in fixed.into_iter().chain([LanguagePreference::System]) {
            let json = serde_json::to_string(&pref).unwrap();
            assert_eq!(
                serde_json::from_str::<LanguagePreference>(&json).unwrap(),
                pref
            );
        }
        assert!(serde_json::from_str::<LanguagePreference>("\"xx\"").is_err());
    }

    #[test]
    fn native_names_are_in_their_own_language() {
        // FR-006-11
        assert_eq!(Language::PtBr.native_name(), "Português (Brasil)");
        assert_eq!(Language::Es.native_name(), "Español");
        assert_eq!(Language::En.native_name(), "English");
        assert_eq!(Language::De.native_name(), "Deutsch");
        assert_eq!(Language::Fr.native_name(), "Français");
        assert_eq!(Language::It.native_name(), "Italiano");
        assert_eq!(Language::Ja.native_name(), "日本語");
        assert_eq!(Language::Ko.native_name(), "한국어");
        assert_eq!(Language::Nl.native_name(), "Nederlands");
        assert_eq!(Language::Pl.native_name(), "Polski");
        assert_eq!(Language::Ru.native_name(), "Русский");
        assert_eq!(Language::Tr.native_name(), "Türkçe");
        assert_eq!(Language::Zh.native_name(), "简体中文");
        assert_eq!(Language::ZhTw.native_name(), "繁體中文");
    }

    #[test]
    fn codes_round_trip() {
        // FR-006-09
        for lang in Language::ALL {
            assert_eq!(Language::from_code(lang.code()), Some(lang));
        }
    }
}
