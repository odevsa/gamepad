//! Microsoft Xbox 360.
//!
//! Traced from a photo of the Xbox 360 pad.

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{FullPad, Geometry, Shape, full_pad, symmetric_body};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("Xbox 360"),
    face: FaceButtons::XBOX,
    labels: Labels {
        bumpers: ["LB", "RB"],
        triggers: ["LT", "RT"],
        sticks: ["LS", "RS"],
        select: "Back",
        start: "Start",
        mode: "Guide",
    },
    single_side: None,
    missing: &[],
    geometry,
};

fn geometry() -> Geometry {
    full_pad(FullPad {
        left_stick: (133.0, 119.0),
        right_stick: (291.0, 183.0),
        dpad: (185.0, 183.0),
        face: (344.0, 122.0),
        select: (204.0, 125.0),
        start: (276.0, 125.0),
        mode: (240.0, 126.0),
        mode_radius: 17.0,
        menu: (18.0, 13.0),
        shoulder: (146.0, 3.0),
        bumper_width: 84.0,
        body: symmetric_body(
            (240.0, 86.0),
            &[
                ((228.0, 86.0), (219.0, 86.0), (209.0, 86.0)),
                ((186.0, 85.0), (178.0, 63.0), (150.0, 63.0)),
                ((132.0, 63.0), (112.0, 70.0), (107.0, 84.0)),
                ((94.0, 104.0), (86.0, 132.0), (81.0, 150.0)),
                ((70.0, 186.0), (62.0, 232.0), (62.0, 266.0)),
                ((62.0, 304.0), (76.0, 326.0), (93.0, 326.0)),
                ((116.0, 326.0), (130.0, 304.0), (143.0, 290.0)),
                ((162.0, 268.0), (182.0, 251.0), (216.0, 247.0)),
                ((224.0, 247.0), (232.0, 247.0), (240.0, 247.0)),
            ],
        ),
        // Round d-pad dish.
        extras: vec![Shape::Circle((185.0, 183.0), 33.0)],
    })
}
