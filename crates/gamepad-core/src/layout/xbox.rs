//! Microsoft Xbox One, also used for other Xbox pads without a layout of their own.
//!
//! Traced from a photo of the Xbox Series pad, which has the same shape.

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{FullPad, Geometry, full_pad, symmetric_body};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("Xbox"),
    face: FaceButtons::XBOX,
    labels: Labels {
        bumpers: ["LB", "RB"],
        triggers: ["LT", "RT"],
        sticks: ["LS", "RS"],
        select: "View",
        start: "Menu",
        mode: "Guide",
    },
    single_side: None,
    missing: &[],
    geometry,
};

pub(super) fn geometry() -> Geometry {
    full_pad(FullPad {
        left_stick: (142.0, 131.0),
        right_stick: (287.0, 197.0),
        dpad: (190.0, 205.0),
        face: (340.0, 135.0),
        select: (212.0, 134.0),
        start: (268.0, 134.0),
        mode: (240.0, 98.0),
        mode_radius: 13.0,
        menu: (18.0, 13.0),
        shoulder: (150.0, 3.0),
        bumper_width: 84.0,
        body: symmetric_body(
            (240.0, 72.0),
            &[
                ((214.0, 72.0), (196.0, 64.0), (172.0, 63.0)),
                ((150.0, 61.0), (128.0, 64.0), (116.0, 79.0)),
                ((100.0, 102.0), (88.0, 126.0), (79.0, 150.0)),
                ((64.0, 190.0), (49.0, 238.0), (49.0, 268.0)),
                ((49.0, 304.0), (66.0, 325.0), (84.0, 325.0)),
                ((106.0, 325.0), (116.0, 302.0), (127.0, 286.0)),
                ((142.0, 262.0), (152.0, 250.0), (178.0, 250.0)),
                ((198.0, 250.0), (220.0, 250.0), (240.0, 250.0)),
            ],
        ),
        extras: vec![],
    })
}
