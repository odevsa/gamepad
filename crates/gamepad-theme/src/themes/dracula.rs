//! Dracula, from the official specification <https://draculatheme.com/contribute>.
//! Background #282a36, Current Line #44475a, Foreground #f8f8f2, Comment #6272a4,
//! Cyan #8be9fd, Green #50fa7b, Orange #ffb86c, Pink #ff79c6, Purple #bd93f9,
//! Red #ff5555, Yellow #f1fa8c. Darker shades follow Dracula Pro UI conventions.
use crate::{Palette, Rgba};

pub(crate) const PALETTE: Palette = Palette {
    background: Rgba::hex(0x21222c),
    surface: Rgba::hex(0x282a36),
    surface_raised: Rgba::hex(0x343746),
    border: Rgba::hex(0x383a4a),
    border_strong: Rgba::hex(0x44475a),
    text: Rgba::hex(0xf8f8f2),
    text_muted: Rgba::hex(0xa9b1d6),
    text_subtle: Rgba::hex(0x6272a4),
    accent: Rgba::hex(0xbd93f9),
    accent_hover: Rgba::hex(0xcaa8fa),
    accent_soft: Rgba::hex(0xbd93f9).with_alpha(0x2e),
    accent_fg: Rgba::hex(0x21222c),
    success: Rgba::hex(0x50fa7b),
    warning: Rgba::hex(0xffb86c),
    danger: Rgba::hex(0xff5555),
    info: Rgba::hex(0x8be9fd),
    focus_ring: Rgba::hex(0xff79c6).with_alpha(0xb3),
    overlay: Rgba::hex(0x000000).with_alpha(0x8c),
    shadow: Rgba::hex(0x000000).with_alpha(0x59),
    controller_line: Rgba::hex(0x8f9bcf),
    controller_fill: Rgba::hex(0x2c2e3b),
    face_green: Rgba::hex(0x50fa7b),
    face_red: Rgba::hex(0xff5555),
    face_blue: Rgba::hex(0x8be9fd),
    face_yellow: Rgba::hex(0xf1fa8c),
    face_pink: Rgba::hex(0xff79c6),
};
