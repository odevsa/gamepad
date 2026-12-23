//! Sony PlayStation 5 (DualSense): the PlayStation 4 drawing plus Mute (FR-003-26).

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::playstation;
use super::shapes::{Geometry, Shape};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("PlayStation 5"),
    face: FaceButtons::PLAYSTATION,
    labels: Labels {
        bumpers: ["L1", "R1"],
        triggers: ["L2", "R2"],
        sticks: ["L3", "R3"],
        select: "Create",
        start: "Options",
        mode: "PS",
    },
    single_side: None,
    missing: &[],
    geometry,
};

fn geometry() -> Geometry {
    let mut geometry = playstation::geometry();
    // Mute, below the PS button. A decoration: the Linux driver does not report it.
    geometry
        .decorations
        .push(Shape::RoundRect(230.0, 209.0, 20.0, 8.0, 4.0));
    geometry
}
