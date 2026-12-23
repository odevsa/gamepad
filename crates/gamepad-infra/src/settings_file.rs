//! JSON settings repository (spec 007).

use gamepad_core::settings::{Settings, SettingsRepository};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Stores [`Settings`] as `settings.json` inside a directory.
#[derive(Debug, Clone)]
pub struct JsonSettingsRepository {
    file: Option<PathBuf>,
}

impl JsonSettingsRepository {
    /// Repository in the OS config dir (FR-007-02); in-memory only if unknown.
    pub fn in_config_dir() -> Self {
        Self {
            file: crate::paths::config_dir().map(|d| d.join(crate::paths::SETTINGS_FILE)),
        }
    }

    /// Repository at an explicit directory (tests, portable mode).
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: Some(dir.join(crate::paths::SETTINGS_FILE)),
        }
    }
}

impl SettingsRepository for JsonSettingsRepository {
    fn load(&self) -> Settings {
        let Some(file) = &self.file else {
            return Settings::default();
        };
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Settings::default(),
            Err(e) => {
                log::warn!("cannot read {}: {e}", file.display());
                return Settings::default();
            }
        };
        match Settings::from_json(&text) {
            Ok(settings) => settings,
            Err(e) => {
                // FR-007-03: keep the broken file for the user, start with defaults.
                let backup = file.with_extension("json.bak");
                log::warn!(
                    "corrupt {} ({e}); moved to {}",
                    file.display(),
                    backup.display()
                );
                if let Err(e) = std::fs::rename(file, &backup) {
                    log::warn!("cannot back up corrupt settings: {e}");
                }
                Settings::default()
            }
        }
    }

    fn save(&self, settings: &Settings) -> Result<(), String> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        write_atomic(file, settings.to_json().as_bytes()).map_err(|e| e.to_string())
    }

    fn location(&self) -> Option<String> {
        self.file.as_ref().map(|f| f.display().to_string())
    }
}

/// Writes to a temp file in the same directory, then renames over the target (FR-007-04).
fn write_atomic(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = file.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir)?;
    let tmp = file.with_extension("json.tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults() {
        // FR-007-03
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            JsonSettingsRepository::in_dir(dir.path()).load(),
            Settings::default()
        );
    }

    #[test]
    fn save_then_load_round_trips_and_creates_dirs() {
        // FR-007-02, FR-007-04
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("a/b");
        let repo = JsonSettingsRepository::in_dir(&nested);
        let mut s = Settings::default();
        s.devices.insert("ff".into(), Default::default());
        repo.save(&s).unwrap();
        assert_eq!(repo.load(), s);
        assert!(
            !nested.join("settings.json.tmp").exists(),
            "temp file renamed"
        );
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        // FR-007-03
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), "{broken").unwrap();
        let repo = JsonSettingsRepository::in_dir(dir.path());
        assert_eq!(repo.load(), Settings::default());
        assert!(dir.path().join("settings.json.bak").exists());
        assert!(!dir.path().join("settings.json").exists());
    }

    #[test]
    fn location_is_reported() {
        // FR-007-06
        let dir = tempfile::tempdir().unwrap();
        let loc = JsonSettingsRepository::in_dir(dir.path())
            .location()
            .unwrap();
        assert!(loc.ends_with("settings.json"));
    }
}
