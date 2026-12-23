//! Anything else: the neutral fallback (FR-008-05).

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{FullPad, Geometry, full_pad, symmetric_body};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: None,
    face: FaceButtons::XBOX,
    labels: Labels {
        bumpers: ["L1", "R1"],
        triggers: ["L2", "R2"],
        sticks: ["L3", "R3"],
        select: "Select",
        start: "Start",
        mode: "Mode",
    },
    single_side: None,
    missing: &[],
    geometry,
};

fn geometry() -> Geometry {
    full_pad(FullPad {
        left_stick: (186.0, 214.0),
        right_stick: (294.0, 214.0),
        dpad: (134.0, 142.0),
        face: (346.0, 142.0),
        select: (174.0, 100.0),
        start: (306.0, 100.0),
        mode: (240.0, 178.0),
        mode_radius: 10.0,
        menu: (22.0, 13.0),
        shoulder: (130.0, 8.0),
        bumper_width: 92.0,
        body: symmetric_body(
            (240.0, 80.0),
            &[
                ((198.0, 80.0), (168.0, 70.0), (138.0, 70.0)),
                ((104.0, 70.0), (82.0, 82.0), (70.0, 108.0)),
                ((52.0, 150.0), (34.0, 216.0), (36.0, 262.0)),
                ((38.0, 298.0), (62.0, 314.0), (86.0, 312.0)),
                ((108.0, 310.0), (118.0, 294.0), (132.0, 274.0)),
                ((148.0, 252.0), (172.0, 244.0), (240.0, 244.0)),
            ],
        ),
        extras: Vec::new(),
    })
}
