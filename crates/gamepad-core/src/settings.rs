//! Persisted user settings model and its repository port (spec 007).

use crate::diagnostics::Deadzone;
use crate::input::Side;
use gamepad_i18n::LanguagePreference;
use gamepad_theme::ThemePreference;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A control that has a deadzone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeadzoneControl {
    /// Left or right stick.
    Stick(Side),
    /// Left or right trigger.
    Trigger(Side),
}

impl DeadzoneControl {
    /// Factory default of this control (FR-004-03).
    pub const fn default_deadzone(self) -> Deadzone {
        match self {
            DeadzoneControl::Stick(_) => Deadzone::STICK_DEFAULT,
            DeadzoneControl::Trigger(_) => Deadzone::TRIGGER_DEFAULT,
        }
    }
}

/// Deadzones of one device model (FR-004-09).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceSettings {
    /// Left stick.
    pub left_stick: Deadzone,
    /// Right stick.
    pub right_stick: Deadzone,
    /// Left trigger.
    pub left_trigger: Deadzone,
    /// Right trigger.
    pub right_trigger: Deadzone,
}

impl Default for DeviceSettings {
    fn default() -> Self {
        Self {
            left_stick: Deadzone::STICK_DEFAULT,
            right_stick: Deadzone::STICK_DEFAULT,
            left_trigger: Deadzone::TRIGGER_DEFAULT,
            right_trigger: Deadzone::TRIGGER_DEFAULT,
        }
    }
}

impl DeviceSettings {
    /// Deadzone of a control.
    pub fn get(&self, control: DeadzoneControl) -> Deadzone {
        match control {
            DeadzoneControl::Stick(Side::Left) => self.left_stick,
            DeadzoneControl::Stick(Side::Right) => self.right_stick,
            DeadzoneControl::Trigger(Side::Left) => self.left_trigger,
            DeadzoneControl::Trigger(Side::Right) => self.right_trigger,
        }
    }

    /// Mutable deadzone of a control.
    pub fn get_mut(&mut self, control: DeadzoneControl) -> &mut Deadzone {
        match control {
            DeadzoneControl::Stick(Side::Left) => &mut self.left_stick,
            DeadzoneControl::Stick(Side::Right) => &mut self.right_stick,
            DeadzoneControl::Trigger(Side::Left) => &mut self.left_trigger,
            DeadzoneControl::Trigger(Side::Right) => &mut self.right_trigger,
        }
    }
}

/// Everything the user can change and that survives restarts (FR-007-01).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Schema version (FR-007-03).
    pub version: u32,
    /// Theme preference.
    pub theme: ThemePreference,
    /// Language preference.
    pub language: LanguagePreference,
    /// Per-device settings keyed by GUID hex.
    pub devices: BTreeMap<String, DeviceSettings>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            theme: ThemePreference::System,
            language: LanguagePreference::System,
            devices: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Current schema version.
    pub const VERSION: u32 = 1;

    /// Settings of a device GUID, or defaults (never inserts).
    pub fn device(&self, guid_hex: &str) -> DeviceSettings {
        self.devices.get(guid_hex).copied().unwrap_or_default()
    }

    /// Parses a settings document leniently: unknown fields are ignored and
    /// missing fields take defaults (FR-007-03).
    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut s: Settings = serde_json::from_str(json).map_err(|e| e.to_string())?;
        s.version = Self::VERSION;
        for d in s.devices.values_mut() {
            for c in [
                DeadzoneControl::Stick(Side::Left),
                DeadzoneControl::Stick(Side::Right),
                DeadzoneControl::Trigger(Side::Left),
                DeadzoneControl::Trigger(Side::Right),
            ] {
                *d.get_mut(c) = d.get(c).sanitized();
            }
        }
        Ok(s)
    }

    /// Serialises to pretty JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_owned())
    }
}

/// Port implemented by infra to load and store settings (FR-007-02).
pub trait SettingsRepository: Send + Sync {
    /// Loads settings; never fails (falls back to defaults and logs).
    fn load(&self) -> Settings;
    /// Stores settings atomically.
    fn save(&self, settings: &Settings) -> Result<(), String>;
    /// Human-readable location, shown in Settings → About.
    fn location(&self) -> Option<String>;
}

/// Generation counter used to debounce saves (FR-007-05): every change bumps the
/// generation; a delayed save only runs if its generation is still the latest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Debouncer {
    generation: u64,
}

impl Debouncer {
    /// Debounce window.
    pub const DELAY_MS: u64 = 500;

    /// Registers a change and returns its generation.
    pub fn bump(&mut self) -> u64 {
        self.generation += 1;
        self.generation
    }

    /// Whether `generation` is still the latest change.
    pub fn is_latest(&self, generation: u64) -> bool {
        self.generation == generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gamepad_i18n::Language;
    use gamepad_theme::ThemeId;

    #[test]
    fn round_trips_through_json() {
        // FR-007-01
        let mut s = Settings {
            theme: ThemePreference::Fixed(ThemeId::Dracula),
            language: LanguagePreference::Fixed(Language::PtBr),
            ..Settings::default()
        };
        s.devices.insert(
            "ab".repeat(16),
            DeviceSettings {
                left_stick: Deadzone {
                    inner: 0.12,
                    outer: 0.95,
                },
                ..DeviceSettings::default()
            },
        );
        assert_eq!(Settings::from_json(&s.to_json()).unwrap(), s);
    }

    #[test]
    fn missing_and_unknown_fields_are_tolerated() {
        // FR-007-03
        let s = Settings::from_json(r#"{"theme":"dark","future":42}"#).unwrap();
        assert_eq!(s.theme, ThemePreference::Fixed(ThemeId::Dark));
        assert_eq!(s.language, LanguagePreference::System);
        assert_eq!(s.version, Settings::VERSION);
    }

    #[test]
    fn corrupt_json_is_an_error() {
        // FR-007-03
        assert!(Settings::from_json("{not json").is_err());
    }

    #[test]
    fn loaded_deadzones_are_sanitized() {
        // FR-004-03
        let s =
            Settings::from_json(r#"{"devices":{"x":{"left_stick":{"inner":0.9,"outer":0.6}}}}"#)
                .unwrap();
        let d = s.device("x").left_stick;
        assert!((d.inner - 0.5).abs() < 1e-5);
    }

    #[test]
    fn unknown_device_gets_defaults() {
        // FR-004-09
        assert_eq!(
            Settings::default().device("nope"),
            DeviceSettings::default()
        );
    }

    #[test]
    fn debouncer_only_latest_generation_saves() {
        // FR-007-05
        let mut d = Debouncer::default();
        let first = d.bump();
        let second = d.bump();
        assert!(!d.is_latest(first));
        assert!(d.is_latest(second));
    }
}
