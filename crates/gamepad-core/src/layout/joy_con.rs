//! Nintendo Switch Joy-Cons, held upright: the left one, the right one and the pair in
//! its grip. The three layouts share one drawing. On a single Joy-Con, SL and SR use the
//! shoulder slots of the missing half (FR-008-14).

use super::definition::{FaceButtons, Labels, LayoutDef};
use super::shapes::{Cmd, Control, Element, Geometry, Pt, Shape, VIEW_W, mirror};
use crate::{Button, Side};

/// The left Joy-Con.
pub(super) static LEFT: LayoutDef = LayoutDef {
    name: Some("Joy-Con (L)"),
    face: FaceButtons::NINTENDO,
    labels: Labels {
        bumpers: ["L", "SL"],
        triggers: ["ZL", "SR"],
        sticks: ["LS", "RS"],
        select: "-",
        start: "+",
        mode: "Capture",
    },
    single_side: Some(Side::Left),
    missing: &[
        Button::South,
        Button::East,
        Button::West,
        Button::North,
        Button::Start,
        Button::RightStick,
    ],
    geometry: || geometry(Side::Left),
};

/// The right Joy-Con.
pub(super) static RIGHT: LayoutDef = LayoutDef {
    name: Some("Joy-Con (R)"),
    face: FaceButtons::NINTENDO,
    labels: Labels {
        bumpers: ["SL", "R"],
        triggers: ["SR", "ZR"],
        sticks: ["LS", "RS"],
        select: "-",
        start: "+",
        mode: "Home",
    },
    single_side: Some(Side::Right),
    missing: &[
        Button::DPadUp,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadRight,
        Button::Select,
        Button::LeftStick,
    ],
    geometry: || geometry(Side::Right),
};

/// Both Joy-Cons combined into one controller, in the Joy-Con grip (FR-003-23).
pub(super) static PAIR: LayoutDef = LayoutDef {
    name: Some("Joy-Con (L/R)"),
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
    geometry: pair_geometry,
};

/// Outline of a single Joy-Con, given for the left one: round outer corners and a
/// straight rail edge (FR-003-18).
fn body(place: impl Fn(Pt) -> Pt) -> Vec<Cmd> {
    vec![
        Cmd::Move(place((278.0, 56.0))),
        Cmd::Line(place((238.0, 56.0))),
        Cmd::Cubic(
            place((209.0, 56.0)),
            place((186.0, 79.0)),
            place((186.0, 108.0)),
        ),
        Cmd::Line(place((186.0, 274.0))),
        Cmd::Cubic(
            place((186.0, 303.0)),
            place((209.0, 326.0)),
            place((238.0, 326.0)),
        ),
        Cmd::Line(place((278.0, 326.0))),
        Cmd::Close,
    ]
}

/// A plus sign: the + button of the right Joy-Con.
fn plus((cx, cy): Pt) -> Shape {
    let (h, l) = (2.5, 8.0);
    Shape::Polygon(vec![
        (cx - h, cy - l),
        (cx + h, cy - l),
        (cx + h, cy - h),
        (cx + l, cy - h),
        (cx + l, cy + h),
        (cx + h, cy + h),
        (cx + h, cy + l),
        (cx - h, cy + l),
        (cx - h, cy + h),
        (cx - l, cy + h),
        (cx - l, cy - h),
        (cx - h, cy - h),
    ])
}

/// Drawing of a single upright Joy-Con, traced from the reference photo (FR-003-18).
/// The right one mirrors the left one, with the stick and the button cluster swapped.
fn geometry(side: Side) -> Geometry {
    let left = side == Side::Left;
    let body = body(if left { |p| p } else { mirror });
    // Rectangle given for the left Joy-Con.
    let rect = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let x = if left { x } else { VIEW_W - x - w };
        Shape::RoundRect(x, y, w, h, r)
    };
    let x = if left { 234.0 } else { VIEW_W - 234.0 };
    let (upper, lower) = ((x, 126.0), (x, 200.0));
    let (stick, cluster) = if left { (upper, lower) } else { (lower, upper) };
    let (bumper, [sl, sr], [up, right, down, west]) = if left {
        (
            Button::LeftBumper,
            [Button::RightBumper, Button::RightTrigger],
            [
                Button::DPadUp,
                Button::DPadRight,
                Button::DPadDown,
                Button::DPadLeft,
            ],
        )
    } else {
        (
            Button::RightBumper,
            [Button::LeftBumper, Button::LeftTrigger],
            [Button::North, Button::East, Button::South, Button::West],
        )
    };
    // SL is the left one when the Joy-Con is held sideways, rail up.
    let (rail_top, rail_bottom) = if left { (sl, sr) } else { (sr, sl) };
    let (menu, menu_shape, mode_shape) = if left {
        (
            Button::Select,
            rect(254.0, 80.0, 16.0, 6.0, 2.0),
            rect(242.0, 242.0, 14.0, 14.0, 3.0),
        )
    } else {
        (
            Button::Start,
            plus((VIEW_W - 262.0, 83.0)),
            Shape::Circle((VIEW_W - 249.0, 249.0), 9.0),
        )
    };
    let (cx, cy) = cluster;
    let (d, r) = (20.0, 10.0);
    let elements = [
        (Control::Trigger(side), rect(204.0, 4.0, 60.0, 25.0, 9.0)),
        (Control::Button(bumper), rect(198.0, 35.0, 72.0, 14.0, 7.0)),
        (Control::Stick(side), Shape::Circle(stick, 23.0)),
        (Control::Button(up), Shape::Circle((cx, cy - d), r)),
        (Control::Button(right), Shape::Circle((cx + d, cy), r)),
        (Control::Button(down), Shape::Circle((cx, cy + d), r)),
        (Control::Button(west), Shape::Circle((cx - d, cy), r)),
        (Control::Button(menu), menu_shape),
        (Control::Button(Button::Mode), mode_shape),
        (
            Control::Button(rail_top),
            rect(281.0, 110.0, 18.0, 42.0, 6.0),
        ),
        (
            Control::Button(rail_bottom),
            rect(281.0, 230.0, 18.0, 42.0, 6.0),
        ),
    ]
    .into_iter()
    .map(|(control, shape)| Element { control, shape })
    .collect();
    Geometry {
        body,
        // The rail.
        decorations: vec![rect(278.0, 66.0, 9.0, 250.0, 2.0)],
        elements,
    }
}

/// How far each Joy-Con of the pair sits from its place in the single drawing.
const PAIR_SHIFT: f32 = 94.0;

/// Handle of the Joy-Con grip, given for the left one. Its inner edge follows the
/// outline of the attached Joy-Con.
fn handle(place: fn(Pt) -> Pt) -> Vec<Cmd> {
    let curve = |a, b, end| Cmd::Cubic(place(a), place(b), place(end));
    vec![
        Cmd::Move(place((92.0, 108.0))),
        curve((74.0, 124.0), (67.0, 170.0), (60.0, 208.0)),
        curve((54.0, 240.0), (46.0, 275.0), (46.0, 297.0)),
        curve((46.0, 316.0), (56.0, 326.0), (74.0, 326.0)),
        curve((90.0, 326.0), (99.0, 320.0), (107.1, 310.9)),
        curve((97.75, 301.5), (92.0, 288.5), (92.0, 274.0)),
        Cmd::Close,
    ]
}

/// Drawing of the pair in its grip, traced from the reference photo (FR-003-23): the
/// two single drawings moved apart, without rails, SL and SR.
fn pair_geometry() -> Geometry {
    let mut outline = handle(|p| p);
    outline.extend(body(|(x, y)| (x - PAIR_SHIFT, y)));
    // Centre of the grip.
    let centre = [
        (184.0, 64.0),
        (189.0, 58.0),
        (291.0, 58.0),
        (296.0, 64.0),
        (296.0, 322.0),
        (291.0, 328.0),
        (189.0, 328.0),
        (184.0, 322.0),
    ];
    outline.push(Cmd::Move(centre[0]));
    outline.extend(centre[1..].iter().map(|p| Cmd::Line(*p)));
    outline.push(Cmd::Close);
    outline.extend(body(|(x, y)| mirror((x - PAIR_SHIFT, y))));
    outline.extend(handle(mirror));

    let mut decorations = vec![
        // Joy-Con mark.
        Shape::RoundRect(219.0, 146.0, 19.0, 42.0, 8.0),
        Shape::Circle((228.5, 157.0), 3.5),
        Shape::RoundRect(242.0, 146.0, 19.0, 42.0, 8.0),
        Shape::Circle((251.5, 170.0), 3.5),
    ];
    // Player LEDs seen through the grip.
    for y in [160.0, 170.5, 181.0, 191.5] {
        decorations.extend([197.0, 283.0].map(|x| Shape::Circle((x, y), 1.5)));
    }

    let mut elements = Vec::new();
    for (side, dx) in [(Side::Left, -PAIR_SHIFT), (Side::Right, PAIR_SHIFT)] {
        let other = if side == Side::Left {
            Side::Right
        } else {
            Side::Left
        };
        for Element { control, shape } in geometry(side).elements {
            let shape = shape.shifted(dx);
            match control {
                // SL and SR are hidden by the grip.
                Control::Button(b) if b == Button::trigger(other) || b == bumper(other) => {}
                // `Mode` is Home here, so Capture has its own button (FR-008-17).
                Control::Button(Button::Mode) if side == Side::Left => elements.push(Element {
                    control: Control::Button(Button::Capture),
                    shape,
                }),
                _ => elements.push(Element { control, shape }),
            }
        }
    }
    Geometry {
        body: outline,
        decorations,
        elements,
    }
}

/// The bumper of `side`.
fn bumper(side: Side) -> Button {
    match side {
        Side::Left => Button::LeftBumper,
        Side::Right => Button::RightBumper,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ButtonLabel, LayoutKind, shapes::path_bounds};
    use super::*;

    #[test]
    fn a_joy_con_has_only_its_own_controls() {
        // FR-003-19
        for (layout, side, other) in [
            (LayoutKind::JoyConLeft, Side::Left, Side::Right),
            (LayoutKind::JoyConRight, Side::Right, Side::Left),
        ] {
            assert!(layout.has_side(side) && !layout.has_side(other));
            assert!(layout.has_button(Button::stick_click(side)));
            assert!(!layout.has_button(Button::stick_click(other)));
            let count = Button::ALL
                .iter()
                .filter(|b| layout.has_button(**b))
                .count();
            assert_eq!(count, 11, "{layout:?}");
            // SL and SR sit in the shoulder slots of the missing half.
            assert_eq!(
                layout.label(Button::trigger(other)),
                ButtonLabel::Text("SR")
            );
        }
        assert!(LayoutKind::JoyConLeft.has_button(Button::DPadUp));
        assert!(!LayoutKind::JoyConLeft.has_button(Button::South));
        assert!(LayoutKind::JoyConRight.has_button(Button::South));
        assert!(!LayoutKind::JoyConRight.has_button(Button::DPadUp));
        assert!(
            Button::ALL
                .iter()
                .all(|b| LayoutKind::JoyConPair.has_button(*b))
        );
        assert!(Side::ALL.iter().all(|s| LayoutKind::Nintendo.has_side(*s)));
    }

    #[test]
    fn the_pair_has_both_joy_cons_in_place() {
        // FR-003-23
        let pair = LayoutKind::JoyConPair.geometry();
        let find = |g: &Geometry, control| {
            let element = g.elements.iter().find(|e| e.control == control);
            element.unwrap().shape.clone()
        };
        let single = |side| match side {
            Side::Left => LayoutKind::JoyConLeft.geometry(),
            Side::Right => LayoutKind::JoyConRight.geometry(),
        };
        for (side, dx, button) in [
            (Side::Left, -PAIR_SHIFT, Button::DPadUp),
            (Side::Right, PAIR_SHIFT, Button::South),
        ] {
            for control in [
                Control::Stick(side),
                Control::Trigger(side),
                Control::Button(bumper(side)),
                Control::Button(button),
            ] {
                let expected = find(single(side), control).shifted(dx);
                assert_eq!(find(pair, control), expected, "{control:?}");
            }
        }
        // `Mode` is Home, on the right half; Capture is on the left one.
        let home = find(pair, Control::Button(Button::Mode));
        assert!(home.center().0 > VIEW_W / 2.0);
        let capture = find(pair, Control::Button(Button::Capture));
        let single_capture = find(single(Side::Left), Control::Button(Button::Mode));
        assert_eq!(capture, single_capture.shifted(-PAIR_SHIFT));
        assert_eq!(
            LayoutKind::JoyConPair.label(Button::Mode),
            ButtonLabel::Text("Home")
        );
    }

    #[test]
    fn joy_cons_mirror_each_other() {
        // FR-003-18
        let [left, right] =
            [LayoutKind::JoyConLeft, LayoutKind::JoyConRight].map(LayoutKind::geometry);
        let (a, top, c, bottom) = path_bounds(&left.body);
        assert_eq!(
            path_bounds(&right.body),
            (VIEW_W - c, top, VIEW_W - a, bottom)
        );
        let center = |g: &Geometry, control| {
            let element = g.elements.iter().find(|e| e.control == control);
            element.unwrap().shape.center()
        };
        // The stick is above the buttons on the left one and below them on the right one.
        let button = |b| Control::Button(b);
        assert!(
            center(left, Control::Stick(Side::Left)).1 < center(left, button(Button::DPadUp)).1
        );
        assert!(
            center(right, Control::Stick(Side::Right)).1 > center(right, button(Button::South)).1
        );
        // SL is the upper rail button on the left one, the lower one on the right one.
        assert!(
            center(left, button(Button::RightBumper)).1
                < center(left, button(Button::RightTrigger)).1
        );
        assert!(
            center(right, button(Button::LeftBumper)).1
                > center(right, button(Button::LeftTrigger)).1
        );
    }
}
