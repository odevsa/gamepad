//! Nintendo Wii U Pro Controller (FR-003-21).
//!
//! Traced from a photo of the Wii U Pro Controller: dipped top edge, wide grips.

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{FullPad, Geometry, Shape, full_pad, symmetric_body};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("Wii U Pro"),
    face: FaceButtons::NINTENDO,
    labels: Labels {
        bumpers: ["L", "R"],
        triggers: ["ZL", "ZR"],
        sticks: ["LS", "RS"],
        select: "Select",
        start: "Start",
        mode: "Home",
    },
    single_side: None,
    missing: &[],
    geometry,
};

fn geometry() -> Geometry {
    full_pad(FullPad {
        left_stick: (129.0, 138.0),
        right_stick: (351.0, 138.0),
        dpad: (170.0, 202.0),
        face: (310.0, 202.0),
        select: (208.0, 152.0),
        start: (272.0, 152.0),
        mode: (240.0, 152.0),
        mode_radius: 9.0,
        menu: (15.0, 15.0),
        shoulder: (134.0, 4.0),
        bumper_width: 72.0,
        body: symmetric_body(
            (240.0, 85.0),
            &[
                ((214.0, 85.0), (190.0, 79.0), (168.0, 71.0)),
                ((158.0, 67.0), (148.0, 66.0), (136.0, 66.0)),
                ((122.0, 66.0), (110.0, 70.0), (103.0, 80.0)),
                ((95.0, 91.0), (89.0, 103.0), (84.0, 118.0)),
                ((74.0, 147.0), (67.0, 168.0), (63.0, 190.0)),
                ((58.0, 216.0), (54.0, 242.0), (54.0, 270.0)),
                ((54.0, 304.0), (62.0, 324.0), (81.0, 324.0)),
                ((96.0, 324.0), (102.0, 318.0), (112.0, 308.0)),
                ((126.0, 294.0), (138.0, 282.0), (152.0, 272.0)),
                ((170.0, 259.0), (190.0, 250.0), (214.0, 250.0)),
                ((224.0, 250.0), (232.0, 250.0), (240.0, 250.0)),
            ],
        ),
        // Power button (not reported by the pad) and the four player LEDs.
        extras: vec![
            Shape::Circle((240.0, 198.0), 8.0),
            Shape::Circle((219.0, 241.0), 1.5),
            Shape::Circle((233.0, 241.0), 1.5),
            Shape::Circle((247.0, 241.0), 1.5),
            Shape::Circle((261.0, 241.0), 1.5),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Control, LayoutKind, shapes::mirror};
    use crate::{Button, Side};

    #[test]
    fn wii_u_pro_has_both_sticks_above_the_buttons() {
        // FR-003-21
        let g = LayoutKind::WiiUPro.geometry();
        let center = |control| {
            let element = g.elements.iter().find(|e| e.control == control);
            element.unwrap().shape.center()
        };
        let button = |b| center(Control::Button(b));
        let [left, right] = Side::ALL.map(|s| center(Control::Stick(s)));
        assert_eq!(left, mirror(right));
        // The d-pad and the face buttons sit below the sticks, closer to the centre.
        assert!(button(Button::DPadUp).1 > left.1 && button(Button::DPadUp).0 > left.0);
        assert!(button(Button::North).1 > right.1 && button(Button::North).0 < right.0);
        // Select, Home and Start share one row.
        let [select, home, start] = [Button::Select, Button::Mode, Button::Start].map(button);
        assert!(select.1 == home.1 && home.1 == start.1);
        assert!(select.0 < home.0 && home.0 < start.0);
    }
}
