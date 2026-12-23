//! Sony PlayStation 4, also used for other Sony pads without a layout of their own.
//!
//! Traced from a photo of the DualShock 4: raised shoulders beside a flat touchpad edge, long grips, and a bulge under each stick.

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{FullPad, Geometry, Shape, full_pad, symmetric_body};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("PlayStation"),
    face: FaceButtons::PLAYSTATION,
    labels: Labels {
        bumpers: ["L1", "R1"],
        triggers: ["L2", "R2"],
        sticks: ["L3", "R3"],
        select: "Share",
        start: "Options",
        mode: "PS",
    },
    single_side: None,
    missing: &[],
    geometry,
};

pub(super) fn geometry() -> Geometry {
    full_pad(FullPad {
        left_stick: (175.0, 197.0),
        right_stick: (305.0, 197.0),
        dpad: (112.0, 140.0),
        face: (368.0, 140.0),
        select: (164.0, 104.0),
        start: (316.0, 104.0),
        mode: (240.0, 195.0),
        mode_radius: 9.0,
        menu: (9.0, 19.0),
        shoulder: (115.0, 4.0),
        bumper_width: 72.0,
        body: symmetric_body(
            (240.0, 79.0),
            &[
                ((212.0, 79.0), (184.0, 79.0), (160.0, 79.0)),
                ((152.0, 79.0), (150.0, 67.0), (138.0, 67.0)),
                ((122.0, 65.0), (106.0, 65.0), (94.0, 68.0)),
                ((80.0, 72.0), (70.0, 98.0), (63.0, 118.0)),
                ((50.0, 162.0), (37.0, 214.0), (37.0, 256.0)),
                ((37.0, 296.0), (50.0, 321.0), (74.0, 321.0)),
                ((102.0, 321.0), (114.0, 306.0), (122.0, 284.0)),
                ((128.0, 262.0), (132.0, 236.0), (154.0, 233.0)),
                ((164.0, 232.0), (172.0, 237.0), (184.0, 235.0)),
                ((196.0, 233.0), (204.0, 225.0), (216.0, 225.0)),
                ((224.0, 225.0), (232.0, 225.0), (240.0, 225.0)),
            ],
        ),
        // Touchpad.
        extras: vec![Shape::RoundRect(178.0, 84.0, 124.0, 64.0, 8.0)],
    })
}
