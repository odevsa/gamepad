//! Typed internationalisation for Gamepad (spec 006, ADR-0006).
//!
//! * [`Language`]: supported UI languages and OS-locale detection.
//! * [`TextKey`]: every user-visible string; locales translate it exhaustively.
//! * [`I18n`]: the active translator, cheap to copy.

mod keys;
mod language;
mod locales;

pub use keys::TextKey;
pub use language::{Language, LanguagePreference};

/// Translator bound to one [`Language`]. `Copy`, so views can hold it freely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct I18n {
    language: Language,
}

impl I18n {
    /// Creates a translator for `language`.
    pub const fn new(language: Language) -> Self {
        Self { language }
    }

    /// Resolves a preference against the OS locale (`None` when unknown).
    pub fn from_preference(preference: LanguagePreference, os_locale: Option<&str>) -> Self {
        Self::new(preference.resolve(os_locale))
    }

    /// The language this translator renders.
    pub const fn language(&self) -> Language {
        self.language
    }

    /// Translation of `key`.
    pub fn t(&self, key: TextKey) -> &'static str {
        locales::translate(self.language, key)
    }

    /// Translation of `key` with `{name}` placeholders replaced by `args`.
    ///
    /// ```
    /// use gamepad_i18n::{I18n, Language, TextKey};
    /// let i18n = I18n::new(Language::En);
    /// assert_eq!(i18n.fmt(TextKey::BatteryPercent, &[("percent", "80")]), "Battery 80%");
    /// ```
    pub fn fmt(&self, key: TextKey, args: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_owned();
        for (name, value) in args {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::new(Language::En)
    }
}

/// Extracts the sorted `{placeholder}` names of a template (used by tests and tooling).
pub fn placeholders(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                names.push(&after[..end]);
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    names.sort_unstable();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_non_empty_in_every_language() {
        // FR-006-04
        for lang in Language::ALL {
            let i18n = I18n::new(lang);
            for &key in TextKey::ALL {
                assert!(!i18n.t(key).trim().is_empty(), "{lang:?} {key:?} is empty");
            }
        }
    }

    #[test]
    fn placeholders_match_across_languages() {
        // FR-006-05
        for &key in TextKey::ALL {
            let reference = placeholders(I18n::new(Language::En).t(key));
            for lang in Language::ALL {
                assert_eq!(
                    placeholders(I18n::new(lang).t(key)),
                    reference,
                    "{lang:?} {key:?} placeholder mismatch"
                );
            }
        }
    }

    #[test]
    fn fmt_replaces_all_placeholders() {
        // FR-006-05
        let i18n = I18n::new(Language::PtBr);
        let s = i18n.fmt(TextKey::BatteryPercent, &[("percent", "42")]);
        assert!(s.contains("42"));
        assert!(!s.contains('{'));
    }

    #[test]
    fn non_english_locales_are_actually_translated() {
        // FR-006-09: guards against copy-pasted English placeholders.
        for lang in Language::ALL.into_iter().filter(|l| *l != Language::En) {
            let i18n = I18n::new(lang);
            let same = TextKey::ALL
                .iter()
                .filter(|k| i18n.t(**k) == I18n::new(Language::En).t(**k))
                .count();
            assert!(
                same * 4 < TextKey::ALL.len(),
                "{lang:?}: {same} keys identical to English"
            );
        }
    }
}
