//! Nintendo (Switch Pro).

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{Control, Element, FullPad, Geometry, Shape, full_pad, symmetric_body};
use crate::Button;

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("Nintendo"),
    face: FaceButtons::NINTENDO,
    labels: Labels {
        bumpers: ["L", "R"],
        triggers: ["ZL", "ZR"],
        sticks: ["LS", "RS"],
        select: "-",
        start: "+",
        mode: "Home",
    },
    single_side: None,
    missing: &[],
    geometry,
};

fn geometry() -> Geometry {
    let mut geometry = full_pad(FullPad {
        left_stick: (138.0, 140.0),
        right_stick: (292.0, 206.0),
        dpad: (188.0, 206.0),
        face: (342.0, 140.0),
        select: (204.0, 112.0),
        start: (276.0, 112.0),
        mode: (262.0, 150.0),
        mode_radius: 9.0,
        menu: (22.0, 13.0),
        shoulder: (130.0, 8.0),
        bumper_width: 92.0,
        body: symmetric_body(
            (240.0, 80.0),
            &[
                ((196.0, 80.0), (164.0, 72.0), (136.0, 72.0)),
                ((102.0, 72.0), (80.0, 86.0), (70.0, 112.0)),
                ((54.0, 156.0), (40.0, 220.0), (42.0, 262.0)),
                ((44.0, 298.0), (70.0, 314.0), (92.0, 310.0)),
                ((114.0, 306.0), (126.0, 286.0), (140.0, 266.0)),
                ((154.0, 248.0), (176.0, 242.0), (240.0, 242.0)),
            ],
        ),
        extras: vec![],
    });
    geometry.elements.push(Element {
        control: Control::Button(Button::Capture),
        shape: Shape::RoundRect(211.0, 143.0, 14.0, 14.0, 3.0),
    });
    geometry
}
