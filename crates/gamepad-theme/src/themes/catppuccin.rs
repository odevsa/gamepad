//! Catppuccin Mocha, from the official palette <https://catppuccin.com/palette>.
//! crust #11111b, mantle #181825, base #1e1e2e, surface0 #313244, surface1 #45475a,
//! overlay1 #7f849c, subtext0 #a6adc8, text #cdd6f4, mauve #cba6f7, blue #89b4fa,
//! sapphire #74c7ec, green #a6e3a1, yellow #f9e2af, peach #fab387, red #f38ba8.
use crate::{Palette, Rgba};

pub(crate) const PALETTE: Palette = Palette {
    background: Rgba::hex(0x181825),
    surface: Rgba::hex(0x1e1e2e),
    surface_raised: Rgba::hex(0x313244),
    border: Rgba::hex(0x313244),
    border_strong: Rgba::hex(0x45475a),
    text: Rgba::hex(0xcdd6f4),
    text_muted: Rgba::hex(0xa6adc8),
    text_subtle: Rgba::hex(0x7f849c),
    accent: Rgba::hex(0xcba6f7),
    accent_hover: Rgba::hex(0xd8bcf9),
    accent_soft: Rgba::hex(0xcba6f7).with_alpha(0x2e),
    accent_fg: Rgba::hex(0x11111b),
    success: Rgba::hex(0xa6e3a1),
    warning: Rgba::hex(0xfab387),
    danger: Rgba::hex(0xf38ba8),
    info: Rgba::hex(0x74c7ec),
    focus_ring: Rgba::hex(0xb4befe).with_alpha(0xb3),
    overlay: Rgba::hex(0x11111b).with_alpha(0x99),
    shadow: Rgba::hex(0x000000).with_alpha(0x59),
    controller_line: Rgba::hex(0x9399b2),
    controller_fill: Rgba::hex(0x24243a),
    face_green: Rgba::hex(0xa6e3a1),
    face_red: Rgba::hex(0xf38ba8),
    face_blue: Rgba::hex(0x89b4fa),
    face_yellow: Rgba::hex(0xf9e2af),
    face_pink: Rgba::hex(0xf5c2e7),
};
