//! Sony PlayStation 3 (DualShock 3, Sixaxis).

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{Cmd, Control, Element, Geometry, Pt, Shape, cross, mirror, symmetric_body};
use crate::{Button, Side};

pub(super) static LAYOUT: LayoutDef = LayoutDef {
    name: Some("PlayStation 3"),
    face: FaceButtons::PLAYSTATION,
    labels: Labels {
        bumpers: ["L1", "R1"],
        triggers: ["L2", "R2"],
        sticks: ["L3", "R3"],
        select: "Select",
        start: "Start",
        mode: "PS",
    },
    single_side: None,
    missing: &[],
    geometry,
};

/// Measures of the left half: round panel and stick housing.
const PANEL: (Pt, f32) = ((108.0, 165.0), 69.0);
const HOUSING: (Pt, f32) = ((174.0, 230.0), 45.0);

/// Left round panel, cut where the stick housing covers it.
fn left_panel() -> Vec<Pt> {
    let ((cx, cy), radius) = PANEL;
    let ((hx, hy), housing) = HOUSING;
    let (dx, dy) = (hx - cx, hy - cy);
    (0..180u8)
        .map(|i| {
            let (sin, cos) = (f32::from(i) * 2.0).to_radians().sin_cos();
            // Distance along this ray to the housing, if the ray meets it.
            let along = dx * cos + dy * sin;
            let disc = along * along - (dx * dx + dy * dy - housing * housing);
            let len = if along > 0.0 && disc >= 0.0 {
                radius.min(along - disc.sqrt())
            } else {
                radius
            };
            (cx + len * cos, cy + len * sin)
        })
        .collect()
}

/// Traced from a photo of the DualShock 3: a shoulder lobe rises behind each round
/// panel and the stick housings bulge out of the lower edge.
fn body() -> Vec<Cmd> {
    symmetric_body(
        (240.0, 98.0),
        &[
            ((208.0, 98.0), (176.0, 98.0), (146.0, 98.0)),
            ((143.0, 80.0), (141.0, 68.0), (130.0, 68.0)),
            ((116.0, 68.0), (100.0, 68.0), (86.0, 68.0)),
            ((74.0, 68.0), (72.0, 84.0), (70.0, 107.4)),
            ((66.0, 110.0), (62.5, 113.0), (59.2, 116.2)),
            ((48.0, 127.4), (40.0, 146.0), (35.6, 165.0)),
            ((30.0, 196.0), (17.5, 240.0), (17.5, 268.0)),
            ((17.5, 300.0), (38.0, 321.0), (69.0, 321.0)),
            ((90.0, 321.0), (100.0, 309.0), (112.0, 290.0)),
            ((121.0, 277.0), (131.0, 262.0), (138.0, 257.0)),
            ((146.5, 268.4), (159.8, 275.0), (174.0, 275.0)),
            ((193.7, 275.0), (211.2, 262.1), (217.0, 243.3)),
            ((224.0, 243.3), (232.0, 243.3), (240.0, 243.3)),
        ],
    )
}

/// Drawing of the DualShock 3, traced from the reference photo (FR-003-22).
fn geometry() -> Geometry {
    let mirrored = |pts: &[Pt]| Shape::Polygon(pts.iter().copied().map(mirror).collect());
    let (dpad, _) = PANEL;
    let (stick, housing) = HOUSING;
    let face = mirror(dpad);
    let panel = left_panel();
    let (cx, cy) = dpad;
    // A d-pad key points at the centre; `turn` rotates the upper one into place.
    let key = |turn: fn(Pt) -> Pt| {
        let pts = [
            (-12.0, -35.0),
            (12.0, -35.0),
            (12.0, -19.0),
            (0.0, -8.0),
            (-12.0, -19.0),
        ];
        let place = |p| {
            let (x, y) = turn(p);
            (cx + x, cy + y)
        };
        Shape::Polygon(pts.into_iter().map(place).collect())
    };
    let (fx, fy) = face;
    let (d, r) = (35.0, 14.0);
    let button = Control::Button;
    let elements = [
        (
            Control::Trigger(Side::Left),
            Shape::RoundRect(76.0, 6.0, 64.0, 34.0, 12.0),
        ),
        (
            Control::Trigger(Side::Right),
            Shape::RoundRect(340.0, 6.0, 64.0, 34.0, 12.0),
        ),
        (
            button(Button::RightBumper),
            Shape::RoundRect(336.0, 48.0, 72.0, 14.0, 7.0),
        ),
        (
            button(Button::LeftBumper),
            Shape::RoundRect(72.0, 48.0, 72.0, 14.0, 7.0),
        ),
        (Control::Stick(Side::Left), Shape::Circle(stick, 38.0)),
        (
            Control::Stick(Side::Right),
            Shape::Circle(mirror(stick), 38.0),
        ),
        (button(Button::DPadUp), key(|p| p)),
        (button(Button::DPadDown), key(|(x, y)| (-x, -y))),
        (button(Button::DPadLeft), key(|(x, y)| (y, -x))),
        (button(Button::DPadRight), key(|(x, y)| (-y, x))),
        (button(Button::South), Shape::Circle((fx, fy + d), r)),
        (button(Button::East), Shape::Circle((fx + d, fy), r)),
        (button(Button::West), Shape::Circle((fx - d, fy), r)),
        (button(Button::North), Shape::Circle((fx, fy - d), r)),
        (
            button(Button::Select),
            Shape::RoundRect(190.0, 158.0, 20.0, 13.0, 2.0),
        ),
        (
            button(Button::Start),
            Shape::Polygon(vec![(269.0, 157.0), (293.0, 164.5), (269.0, 172.0)]),
        ),
        (button(Button::Mode), Shape::Circle((240.0, 189.0), 14.0)),
    ]
    .into_iter()
    .map(|(control, shape)| Element { control, shape })
    .collect();
    Geometry {
        body: body(),
        // Round panels with a cross-shaped recess, and the stick housings.
        decorations: vec![
            mirrored(&panel),
            Shape::Polygon(panel),
            cross(dpad, 19.0, 34.0),
            cross(face, 19.0, 34.0),
            Shape::Circle(stick, housing),
            Shape::Circle(mirror(stick), housing),
        ],
        elements,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{LayoutKind, shapes::path_bounds};
    use super::*;

    #[test]
    fn playstation_3_follows_the_dualshock_3() {
        // FR-003-22
        let g = LayoutKind::PlayStation3.geometry();
        let shape = |control| {
            &g.elements
                .iter()
                .find(|e| e.control == control)
                .unwrap()
                .shape
        };
        // Four separate d-pad keys, each on its side of the panel.
        let ((cx, cy), radius) = PANEL;
        for (b, dx, dy) in [
            (Button::DPadUp, 0.0, -1.0),
            (Button::DPadDown, 0.0, 1.0),
            (Button::DPadLeft, -1.0, 0.0),
            (Button::DPadRight, 1.0, 0.0),
        ] {
            let key = shape(Control::Button(b));
            assert!(matches!(key, Shape::Polygon(p) if p.len() == 5), "{b:?}");
            let (x, y) = key.center();
            assert!((x - cx) * dx + (y - cy) * dy > 15.0, "{b:?}");
        }
        // L1/R1 float between the triggers and the body, like on the other layouts.
        let (_, body_top, _, _) = path_bounds(&g.body);
        for side in Side::ALL {
            let bumper = match side {
                Side::Left => Button::LeftBumper,
                Side::Right => Button::RightBumper,
            };
            let (_, top, _, bottom) = shape(Control::Button(bumper)).bounds();
            let (_, _, _, trigger_bottom) = shape(Control::Trigger(side)).bounds();
            assert!(trigger_bottom < top && bottom < body_top, "{side:?}");
        }
        // Start is a triangle, Select a rectangle.
        assert!(matches!(shape(Control::Button(Button::Start)), Shape::Polygon(p) if p.len() == 3));
        assert!(matches!(
            shape(Control::Button(Button::Select)),
            Shape::RoundRect(..)
        ));
        // The panel never enters the stick housing.
        let ((hx, hy), housing) = HOUSING;
        for (x, y) in left_panel() {
            assert!((x - hx).hypot(y - hy) > housing - 0.1);
            assert!((x - cx).hypot(y - cy) < radius + 0.1);
        }
    }
}
