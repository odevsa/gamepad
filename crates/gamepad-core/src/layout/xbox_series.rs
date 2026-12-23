//! Microsoft Xbox Series X|S: the Xbox pad plus Share and a round d-pad dish (FR-003-25).

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{Control, Element, Geometry, Shape};
use super::xbox;
use crate::Button;

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("Xbox Series"),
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

fn geometry() -> Geometry {
    let mut geometry = xbox::geometry();
    geometry
        .decorations
        .push(Shape::Circle((190.0, 205.0), 33.0));
    geometry.elements.push(Element {
        control: Control::Button(Button::Capture),
        shape: Shape::RoundRect(232.0, 150.0, 16.0, 11.0, 4.0),
    });
    geometry
}
