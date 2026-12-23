//! Solarized Light, after <https://ethanschoonover.com/solarized>.
//! The accent is a darker shade of the official blue #268bd2, for contrast (FR-005-05).
use crate::{Palette, Rgba};

pub(crate) const PALETTE: Palette = Palette {
    background: Rgba::hex(0xeee8d5),
    surface: Rgba::hex(0xfdf6e3),
    surface_raised: Rgba::hex(0xf3ecd9),
    border: Rgba::hex(0xe3dcc7),
    border_strong: Rgba::hex(0xc9c3b0),
    text: Rgba::hex(0x073642),
    text_muted: Rgba::hex(0x586e75),
    text_subtle: Rgba::hex(0x839496),
    accent: Rgba::hex(0x1a6ca6),
    accent_hover: Rgba::hex(0x155a8a),
    accent_soft: Rgba::hex(0x1a6ca6).with_alpha(0x1c),
    accent_fg: Rgba::hex(0xfdf6e3),
    success: Rgba::hex(0x6b7b00),
    warning: Rgba::hex(0xb58900),
    danger: Rgba::hex(0xdc322f),
    info: Rgba::hex(0x2aa198),
    focus_ring: Rgba::hex(0x268bd2).with_alpha(0xb3),
    overlay: Rgba::hex(0x000000).with_alpha(0x59),
    shadow: Rgba::hex(0x000000).with_alpha(0x1f),
    controller_line: Rgba::hex(0x657b83),
    controller_fill: Rgba::hex(0xf7f0dc),
    face_green: Rgba::hex(0x859900),
    face_red: Rgba::hex(0xdc322f),
    face_blue: Rgba::hex(0x268bd2),
    face_yellow: Rgba::hex(0xb58900),
    face_pink: Rgba::hex(0xd33682),
};
