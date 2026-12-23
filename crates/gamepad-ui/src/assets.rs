//! gpui asset source serving embedded icons (FR-010-05).

use crate::icon::IconName;
use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

/// UI font family embedded in the binary, so text looks the same on every OS and
/// never depends on installed fonts (gpui's `.SystemUIFont` is not resolvable on
/// every Linux setup).
pub const FONT_FAMILY: &str = "Noto Sans";

/// Asset path of the full-colour app icon; draw it with `gpui::img`.
pub const APP_ICON: &str = "app-icon.svg";
const APP_ICON_SVG: &[u8] = include_bytes!("../../../assets/gamepad.svg");

/// Font files to register with `cx.text_system().add_fonts(..)` at start-up.
pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/NotoSans-Medium.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/NotoSans-SemiBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/NotoSans-Bold.ttf").as_slice()),
    ]
}

/// Serves every [`IconName`] and [`APP_ICON`] from memory. Pass to `Application::with_assets`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON {
            return Ok(Some(Cow::Borrowed(APP_ICON_SVG)));
        }
        Ok(IconName::ALL
            .iter()
            .find(|icon| icon.path() == path)
            .map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(IconName::ALL
            .iter()
            .map(|icon| icon.path())
            .chain([APP_ICON])
            .filter(|p| p.starts_with(path))
            .map(SharedString::new_static)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_every_icon() {
        // FR-010-05
        for icon in IconName::ALL {
            assert!(Assets.load(icon.path()).unwrap().is_some());
        }
        assert!(Assets.load(APP_ICON).unwrap().is_some());
        assert!(Assets.load("icons/nope.svg").unwrap().is_none());
    }

    #[test]
    fn embedded_fonts_are_truetype() {
        // FR-010-05
        for font in fonts() {
            assert_eq!(&font[..4], &[0, 1, 0, 0]);
        }
    }
}
