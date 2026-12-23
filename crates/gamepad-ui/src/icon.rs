//! Embedded SVG icons (FR-010-05). `IconName` is the only way to reference one.

use crate::theme::ActiveTheme;
use gpui::{App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, px, svg};

macro_rules! icons {
    ($( $variant:ident => $file:literal ),* $(,)?) => {
        /// An icon of `assets/icons`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum IconName { $( #[doc = $file] $variant ),* }

        impl IconName {
            /// Every icon.
            pub const ALL: &'static [IconName] = &[ $( IconName::$variant ),* ];

            /// Asset path served by [`crate::assets::Assets`].
            pub const fn path(self) -> &'static str {
                match self { $( IconName::$variant => concat!("icons/", $file, ".svg") ),* }
            }

            /// SVG bytes embedded in the binary.
            pub const fn bytes(self) -> &'static [u8] {
                match self {
                    $( IconName::$variant => include_bytes!(concat!("../../../assets/icons/", $file, ".svg")) ),*
                }
            }
        }
    };
}

icons! {
    Gamepad => "gamepad",
    Settings => "settings",
    Sun => "sun",
    Moon => "moon",
    Monitor => "monitor",
    Check => "check",
    ChevronUp => "chevron-up",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    Reset => "reset",
    Sparkles => "sparkles",
    Vibrate => "vibrate",
    Battery => "battery",
    BatteryCharging => "battery-charging",
    Plug => "plug",
    Activity => "activity",
    Close => "close",
    Info => "info",
    Keyboard => "keyboard",
    Globe => "globe",
    Palette => "palette",
    List => "list",
    Target => "target",
    Usb => "usb",
    Wireless => "wireless",
    ShapeCross => "cross",
    ShapeCircle => "circle",
    ShapeSquare => "square",
    ShapeTriangle => "triangle",
}

/// An icon element. Defaults to 16 px in the muted text colour.
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: Pixels,
    color: Option<Hsla>,
}

impl Icon {
    /// New icon.
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: px(16.),
            color: None,
        }
    }

    /// Square size.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Colour (defaults to `text_muted`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().colors.text_muted);
        svg()
            .path(SharedString::new_static(self.name.path()))
            .size(self.size)
            .flex_none()
            .text_color(color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_valid_svg_bytes() {
        // FR-010-05
        for icon in IconName::ALL {
            let text = std::str::from_utf8(icon.bytes()).unwrap();
            assert!(
                text.starts_with("<svg") && text.trim_end().ends_with("</svg>"),
                "{icon:?}"
            );
        }
    }
}
