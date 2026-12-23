//! Config directory and user override files (FR-007-02, FR-008-10, FR-008-06).

use directories::ProjectDirs;
use gamepad_core::layout::LayoutRules;
use std::path::{Path, PathBuf};

/// The app's config directory, e.g. `~/.config/gamepad` on Linux.
pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("io.github", "odevsa", "gamepad").map(|d| d.config_dir().to_path_buf())
}

/// File name of the user's SDL mappings.
pub const SDL_MAPPINGS_FILE: &str = "gamecontrollerdb.txt";
/// File name of the user's layout rules.
pub const LAYOUTS_FILE: &str = "layouts.json";
/// File name of the settings.
pub const SETTINGS_FILE: &str = "settings.json";

/// Reads the user's SDL mapping lines, if the file exists (FR-008-10).
pub fn read_user_sdl_mappings(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(SDL_MAPPINGS_FILE)).ok()
}

/// Reads and validates the user's layout rules; invalid files are ignored with a
/// warning (FR-008-06).
pub fn read_user_layouts(dir: &Path) -> Option<LayoutRules> {
    let path = dir.join(LAYOUTS_FILE);
    let text = std::fs::read_to_string(&path).ok()?;
    match LayoutRules::from_json(&text) {
        Ok(rules) => Some(rules),
        Err(e) => {
            log::warn!("ignoring {}: {e}", path.display());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_user_layouts_are_ignored() {
        // FR-008-06
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(LAYOUTS_FILE), "{ nope").unwrap();
        assert_eq!(read_user_layouts(dir.path()), None);
    }

    #[test]
    fn valid_user_layouts_are_read() {
        // FR-008-04
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(LAYOUTS_FILE),
            r#"{"version":1,"rules":[{"layout":"xbox","vendor":"1234"}]}"#,
        )
        .unwrap();
        assert_eq!(
            read_user_layouts(dir.path()).map(|r| r.rules.len()),
            Some(1)
        );
    }

    #[test]
    fn missing_files_are_none() {
        // FR-008-10
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(read_user_sdl_mappings(dir.path()), None);
        assert_eq!(read_user_layouts(dir.path()), None);
    }
}
