//! Line-art controller geometry per layout family (spec 003). Pure data, built
//! once per layout and cached (NFR-PERF). The painter only draws what is here.
//!
//! Coordinates live in a virtual view box of [`VIEW_W`] × [`VIEW_H`] units.

use gamepad_core::layout::LayoutKind;
use gamepad_core::{Button, Side};
use std::sync::LazyLock;

/// View box width.
pub const VIEW_W: f32 = 480.0;
/// View box height.
pub const VIEW_H: f32 = 330.0;

/// A point in view-box units.
pub type Pt = (f32, f32);

/// A path command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cmd {
    /// Start a sub-path.
    Move(Pt),
    /// Straight line.
    Line(Pt),
    /// Cubic Bézier (control 1, control 2, end).
    Cubic(Pt, Pt, Pt),
    /// Close the sub-path.
    Close,
}

/// A drawable shape.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// Circle (centre, radius).
    Circle(Pt, f32),
    /// Rounded rectangle (x, y, w, h, radius).
    RoundRect(f32, f32, f32, f32, f32),
    /// Closed polygon outline.
    Polygon(Vec<Pt>),
}

/// Axis-aligned bounds `(min_x, min_y, max_x, max_y)` of a path's points.
#[cfg(test)]
fn path_bounds(cmds: &[Cmd]) -> (f32, f32, f32, f32) {
    let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for cmd in cmds {
        let pts: &[Pt] = match cmd {
            Cmd::Move(p) | Cmd::Line(p) => std::slice::from_ref(p),
            Cmd::Cubic(a, c, e) => &[*a, *c, *e][..],
            Cmd::Close => &[],
        };
        for (x, y) in pts {
            b = (b.0.min(*x), b.1.min(*y), b.2.max(*x), b.3.max(*y));
        }
    }
    b
}

impl Shape {
    /// Axis-aligned bounds `(min_x, min_y, max_x, max_y)`.
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        match self {
            Shape::Circle((x, y), r) => (x - r, y - r, x + r, y + r),
            Shape::RoundRect(x, y, w, h, _) => (*x, *y, x + w, y + h),
            Shape::Polygon(pts) => pts
                .iter()
                .fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, (x, y)| {
                    (b.0.min(*x), b.1.min(*y), b.2.max(*x), b.3.max(*y))
                }),
        }
    }

    /// Centre of the bounds.
    pub fn center(&self) -> Pt {
        let (a, b, c, d) = self.bounds();
        ((a + c) / 2.0, (b + d) / 2.0)
    }
}

/// What a control element represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// A digital button.
    Button(Button),
    /// An analog stick (also its click button).
    Stick(Side),
    /// An analog trigger (also its button).
    Trigger(Side),
}

/// A live element of the drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    /// What it represents.
    pub control: Control,
    /// Its outline.
    pub shape: Shape,
}

/// The full drawing of one layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    /// Body outline (stroked, lightly filled).
    pub body: Vec<Cmd>,
    /// Decorative, non-interactive outlines (touchpad, grip lines).
    pub decorations: Vec<Shape>,
    /// Live elements.
    pub elements: Vec<Element>,
}

/// Travel of a stick cap as a fraction of its ring radius.
pub const STICK_CAP_RATIO: f32 = 0.55;

/// Cached geometry of a layout (FR-003-02).
pub fn geometry(layout: LayoutKind) -> &'static Geometry {
    static XBOX: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::Xbox));
    static XBOX_360: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::Xbox360));
    static PLAYSTATION_3: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::PlayStation3));
    static PLAYSTATION: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::PlayStation));
    static NINTENDO: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::Nintendo));
    static JOY_CON_LEFT: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::JoyConLeft));
    static JOY_CON_RIGHT: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::JoyConRight));
    static GENERIC: LazyLock<Geometry> = LazyLock::new(|| build(LayoutKind::Generic));
    match layout {
        LayoutKind::Xbox => &XBOX,
        LayoutKind::Xbox360 => &XBOX_360,
        LayoutKind::PlayStation => &PLAYSTATION,
        LayoutKind::PlayStation3 => &PLAYSTATION_3,
        LayoutKind::Nintendo => &NINTENDO,
        LayoutKind::JoyConLeft => &JOY_CON_LEFT,
        LayoutKind::JoyConRight => &JOY_CON_RIGHT,
        LayoutKind::Generic => &GENERIC,
    }
}

/// Positions of the main clusters for a layout.
struct Placement {
    left_stick: Pt,
    right_stick: Pt,
    dpad: Pt,
    face: Pt,
    select: Pt,
    start: Pt,
    mode: Pt,
    mode_radius: f32,
    /// Width and height of the select/start pills.
    menu: (f32, f32),
    /// Centre x and top y of the left trigger; its bumper hangs below it.
    shoulder: Pt,
    bumper_width: f32,
}

/// Cluster positions, `None` for the Joy-Cons: [`joy_con`] places their controls.
fn placement(layout: LayoutKind) -> Option<Placement> {
    Some(match layout {
        LayoutKind::JoyConLeft | LayoutKind::JoyConRight => return None,
        LayoutKind::Xbox => Placement {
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
        },
        LayoutKind::Xbox360 => Placement {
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
        },
        LayoutKind::PlayStation3 => Placement {
            left_stick: (177.0, 233.0),
            right_stick: (303.0, 233.0),
            dpad: (118.0, 175.0),
            face: (362.0, 175.0),
            select: (203.0, 171.0),
            start: (277.0, 171.0),
            mode: (240.0, 193.0),
            mode_radius: 11.0,
            menu: (18.0, 11.0),
            shoulder: (117.0, 6.0),
            bumper_width: 66.0,
        },
        LayoutKind::Nintendo => Placement {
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
        },
        LayoutKind::PlayStation => Placement {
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
        },
        LayoutKind::Generic => Placement {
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
        },
    })
}

fn mirror(p: Pt) -> Pt {
    (VIEW_W - p.0, p.1)
}

/// Builds a symmetric body from its left half, given as cubic segments from the
/// top centre to the bottom centre.
fn symmetric_body(top: Pt, left_half: &[(Pt, Pt, Pt)]) -> Vec<Cmd> {
    let mut cmds = vec![Cmd::Move(top)];
    cmds.extend(left_half.iter().map(|(a, b, e)| Cmd::Cubic(*a, *b, *e)));
    let bottom = left_half.last().map_or(top, |s| s.2);
    cmds.push(Cmd::Line(mirror(bottom)));
    // Walk the right half back up: reverse segments and swap control points.
    let mut starts: Vec<Pt> = vec![top];
    starts.extend(left_half.iter().map(|s| s.2));
    for (i, (a, b, _)) in left_half.iter().enumerate().rev() {
        cmds.push(Cmd::Cubic(mirror(*b), mirror(*a), mirror(starts[i])));
    }
    cmds.push(Cmd::Close);
    cmds
}

fn body(layout: LayoutKind) -> Vec<Cmd> {
    match layout {
        LayoutKind::JoyConLeft => joy_con_body(|p| p),
        LayoutKind::JoyConRight => joy_con_body(mirror),
        // Traced from a photo of the DualShock 4: raised shoulders beside a flat
        // touchpad edge, long grips, and a bulge under each stick.
        LayoutKind::PlayStation => symmetric_body(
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
        // Traced from a photo of the Xbox 360 pad.
        LayoutKind::Xbox360 => symmetric_body(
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
        // Traced from a photo of the DualShock 3: tall shoulder lobes, short body.
        LayoutKind::PlayStation3 => symmetric_body(
            (240.0, 109.0),
            &[
                ((212.0, 109.0), (184.0, 109.0), (157.0, 109.0)),
                ((152.0, 106.0), (154.0, 96.0), (150.0, 88.0)),
                ((146.0, 74.0), (136.0, 70.0), (118.0, 70.0)),
                ((100.0, 70.0), (88.0, 76.0), (85.0, 88.0)),
                ((82.0, 96.0), (83.0, 102.0), (79.0, 109.0)),
                ((66.0, 118.0), (56.0, 136.0), (53.0, 150.0)),
                ((43.0, 190.0), (31.0, 248.0), (31.0, 278.0)),
                ((31.0, 304.0), (50.0, 318.0), (77.0, 318.0)),
                ((104.0, 318.0), (114.0, 298.0), (124.0, 283.0)),
                ((132.0, 270.0), (138.0, 262.0), (145.0, 260.0)),
                ((154.0, 268.0), (162.0, 274.0), (180.0, 274.0)),
                ((204.0, 274.0), (208.0, 245.0), (226.0, 245.0)),
                ((231.0, 245.0), (236.0, 245.0), (240.0, 245.0)),
            ],
        ),
        LayoutKind::Nintendo => symmetric_body(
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
        // Traced from a photo of the Xbox Series pad.
        LayoutKind::Xbox => symmetric_body(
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
        LayoutKind::Generic => symmetric_body(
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
    }
}

/// D-pad arm width and length (from the centre square).
const DPAD_W: f32 = 17.0;
const DPAD_L: f32 = 19.0;

/// Outline of the whole d-pad cross (decoration, stroked once: no inner seams).
fn dpad_cross((cx, cy): Pt) -> Shape {
    let (h, l) = (DPAD_W / 2.0, DPAD_L);
    Shape::Polygon(vec![
        (cx - h, cy - h - l),
        (cx + h, cy - h - l),
        (cx + h, cy - h),
        (cx + h + l, cy - h),
        (cx + h + l, cy + h),
        (cx + h, cy + h),
        (cx + h, cy + h + l),
        (cx - h, cy + h + l),
        (cx - h, cy + h),
        (cx - h - l, cy + h),
        (cx - h - l, cy - h),
        (cx - h, cy - h),
    ])
}

/// Fill areas of the four arms, inset inside the cross; painted only when pressed.
fn dpad_arms((cx, cy): Pt) -> [(Button, Shape); 4] {
    let (h, l, i, r) = (DPAD_W / 2.0, DPAD_L, 2.0, 3.0);
    let (w, len) = (DPAD_W - 2.0 * i, l + h - i);
    [
        (
            Button::DPadUp,
            Shape::RoundRect(cx - h + i, cy - h - l + i, w, len, r),
        ),
        (
            Button::DPadDown,
            Shape::RoundRect(cx - h + i, cy, w, len, r),
        ),
        (
            Button::DPadLeft,
            Shape::RoundRect(cx - h - l + i, cy - h + i, len, w, r),
        ),
        (
            Button::DPadRight,
            Shape::RoundRect(cx, cy - h + i, len, w, r),
        ),
    ]
}

/// Outline of a single Joy-Con, given for the left one: round outer corners and a
/// straight rail edge (FR-003-18).
fn joy_con_body(place: fn(Pt) -> Pt) -> Vec<Cmd> {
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
fn joy_con(side: Side, body: Vec<Cmd>) -> Geometry {
    let left = side == Side::Left;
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

fn build(layout: LayoutKind) -> Geometry {
    match (layout.single_side(), placement(layout)) {
        (None, Some(p)) => full_pad(layout, p),
        (side, _) => joy_con(side.unwrap_or(Side::Left), body(layout)),
    }
}

fn full_pad(layout: LayoutKind, p: Placement) -> Geometry {
    let mut elements = Vec::new();
    let mut push = |control: Control, shape: Shape| elements.push(Element { control, shape });

    // Triggers (above) and bumpers (on the top edge).
    let (sx, sy) = p.shoulder;
    for (side, bumper, x) in [
        (Side::Left, Button::LeftBumper, sx),
        (Side::Right, Button::RightBumper, VIEW_W - sx),
    ] {
        push(
            Control::Trigger(side),
            Shape::RoundRect(x - 32.0, sy, 64.0, 34.0, 12.0),
        );
        let w = p.bumper_width;
        push(
            Control::Button(bumper),
            Shape::RoundRect(x - w / 2.0, sy + 42.0, w, 14.0, 7.0),
        );
    }

    // Sticks.
    push(
        Control::Stick(Side::Left),
        Shape::Circle(p.left_stick, 30.0),
    );
    push(
        Control::Stick(Side::Right),
        Shape::Circle(p.right_stick, 30.0),
    );

    // D-pad.
    for (button, shape) in dpad_arms(p.dpad) {
        push(Control::Button(button), shape);
    }

    // Face buttons.
    let (fx, fy) = p.face;
    let d = 27.0;
    let r = 12.5;
    push(
        Control::Button(Button::South),
        Shape::Circle((fx, fy + d), r),
    );
    push(
        Control::Button(Button::East),
        Shape::Circle((fx + d, fy), r),
    );
    push(
        Control::Button(Button::West),
        Shape::Circle((fx - d, fy), r),
    );
    push(
        Control::Button(Button::North),
        Shape::Circle((fx, fy - d), r),
    );

    // Menu buttons.
    let (mw, mh) = p.menu;
    let pill = |(x, y): Pt| Shape::RoundRect(x - mw / 2.0, y - mh / 2.0, mw, mh, mw.min(mh) / 2.0);
    push(Control::Button(Button::Select), pill(p.select));
    push(Control::Button(Button::Start), pill(p.start));
    push(
        Control::Button(Button::Mode),
        Shape::Circle(p.mode, p.mode_radius),
    );

    let mut decorations = vec![dpad_cross(p.dpad)];
    match layout {
        // Touchpad.
        LayoutKind::PlayStation => {
            decorations.push(Shape::RoundRect(178.0, 84.0, 124.0, 64.0, 8.0))
        }
        // Capture button.
        LayoutKind::Nintendo => decorations.push(Shape::RoundRect(211.0, 143.0, 14.0, 14.0, 3.0)),
        // Round d-pad dish and Share button.
        LayoutKind::Xbox => {
            decorations.push(Shape::Circle(p.dpad, 33.0));
            decorations.push(Shape::RoundRect(232.0, 150.0, 16.0, 11.0, 4.0));
        }
        // Round d-pad dish.
        LayoutKind::Xbox360 => decorations.push(Shape::Circle(p.dpad, 33.0)),
        // Round panels around the d-pad and the face buttons.
        LayoutKind::PlayStation3 => {
            decorations.push(Shape::Circle(p.dpad, 46.0));
            decorations.push(Shape::Circle(p.face, 46.0));
        }
        LayoutKind::JoyConLeft | LayoutKind::JoyConRight | LayoutKind::Generic => {}
    }

    Geometry {
        body: body(layout),
        decorations,
        elements,
    }
}

/// The drawing of the "no controller" screen: plain outlines without labels,
/// colours or live elements (FR-001-12). It is not a layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Illustration {
    /// Shoulder buttons, painted first so that the body hides their lower edge.
    pub shoulders: [Vec<Cmd>; 2],
    /// Body outline.
    pub body: Vec<Cmd>,
    /// Buttons, sticks and d-pad.
    pub outlines: Vec<Shape>,
}

/// Cached illustration of the empty state (FR-001-12).
pub fn illustration() -> &'static Illustration {
    static ILLUSTRATION: LazyLock<Illustration> = LazyLock::new(build_illustration);
    &ILLUSTRATION
}

fn build_illustration() -> Illustration {
    let g = geometry(LayoutKind::Generic);
    let mut outlines = g.decorations.clone();
    for e in &g.elements {
        match (e.control, &e.shape) {
            (Control::Stick(_), Shape::Circle(c, r)) => {
                outlines.push(e.shape.clone());
                outlines.push(Shape::Circle(*c, r * STICK_CAP_RATIO));
            }
            (
                Control::Trigger(_) | Control::Button(Button::LeftBumper | Button::RightBumper),
                _,
            ) => {}
            (Control::Button(b), _) if b.is_dpad() => {}
            _ => outlines.push(e.shape.clone()),
        }
    }
    let shoulder = |m: fn(Pt) -> Pt| {
        vec![
            Cmd::Move(m((90.0, 92.0))),
            Cmd::Cubic(m((96.0, 66.0)), m((112.0, 58.0)), m((134.0, 58.0))),
            Cmd::Cubic(m((158.0, 58.0)), m((178.0, 64.0)), m((192.0, 82.0))),
        ]
    };
    Illustration {
        shoulders: [shoulder(|p| p), shoulder(mirror)],
        body: g.body.clone(),
        outlines,
    }
}

/// Maps the view box into a target rectangle, preserving aspect ratio and
/// centring it (FR-003-01).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// Uniform scale.
    pub scale: f32,
    /// Horizontal offset.
    pub dx: f32,
    /// Vertical offset.
    pub dy: f32,
}

impl Fit {
    /// Fit for a target of `width` × `height` at `(x, y)`, with `margin` fraction.
    pub fn new(x: f32, y: f32, width: f32, height: f32, margin: f32) -> Self {
        let scale = ((width / VIEW_W).min(height / VIEW_H) * (1.0 - margin)).max(0.0);
        Self {
            scale,
            dx: x + (width - VIEW_W * scale) / 2.0,
            dy: y + (height - VIEW_H * scale) / 2.0,
        }
    }

    /// Transforms a view-box point.
    pub fn apply(&self, (x, y): Pt) -> Pt {
        (self.dx + x * self.scale, self.dy + y * self.scale)
    }
}

/// Stick cap centre for a raw stick position (Y up), in view-box units (FR-003-06).
pub fn stick_cap(center: Pt, ring_radius: f32, x: f32, y: f32) -> Pt {
    let travel = ring_radius * (1.0 - STICK_CAP_RATIO);
    let (x, y) = (x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0));
    (center.0 + x * travel, center.1 - y * travel)
}

/// Opacity of a trigger's accent fill for its analog `value` (FR-003-12).
pub fn trigger_opacity(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(g: &Geometry) -> Vec<Button> {
        let mut out = Vec::new();
        for e in &g.elements {
            match e.control {
                Control::Button(b) => out.push(b),
                Control::Stick(s) => out.push(Button::stick_click(s)),
                Control::Trigger(s) => out.push(Button::trigger(s)),
            }
        }
        out
    }

    #[test]
    fn every_layout_has_every_button_exactly_once() {
        // FR-003-02, FR-003-03, FR-003-19
        for layout in LayoutKind::ALL {
            let mut buttons = covered(geometry(layout));
            buttons.sort();
            let mut all = Button::ALL.to_vec();
            all.retain(|b| layout.has_button(*b));
            all.sort();
            assert_eq!(buttons, all, "{layout:?}");
        }
    }

    #[test]
    fn elements_stay_inside_the_view_box() {
        // FR-003-01
        for layout in LayoutKind::ALL {
            let g = geometry(layout);
            let bounds = g
                .elements
                .iter()
                .map(|e| e.shape.bounds())
                .chain(g.decorations.iter().map(Shape::bounds))
                .chain(std::iter::once(path_bounds(&g.body)));
            for s in bounds {
                let (a, b, c, d) = s;
                assert!(
                    a >= 0.0 && b >= 0.0 && c <= VIEW_W && d <= VIEW_H,
                    "{layout:?} {s:?}"
                );
            }
        }
    }

    #[test]
    fn body_is_symmetric_and_closed() {
        // FR-003-01
        for layout in LayoutKind::ALL {
            let body = &geometry(layout).body;
            assert_eq!(body.last(), Some(&Cmd::Close));
            let (a, _, c, _) = path_bounds(body);
            let symmetric = (a - (VIEW_W - c)).abs() < 1e-3;
            assert_eq!(symmetric, layout.single_side().is_none(), "{layout:?}");
        }
    }

    #[test]
    fn joy_cons_mirror_each_other() {
        // FR-003-18
        let [left, right] = [LayoutKind::JoyConLeft, LayoutKind::JoyConRight].map(geometry);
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

    #[test]
    fn known_families_have_their_own_outline() {
        // FR-003-14, FR-003-15
        let generic = &geometry(LayoutKind::Generic).body;
        for layout in LayoutKind::ALL {
            let same = &geometry(layout).body == generic;
            assert_eq!(same, layout == LayoutKind::Generic, "{layout:?}");
        }
    }

    #[test]
    fn live_elements_do_not_overlap() {
        // FR-003-03
        for layout in LayoutKind::ALL {
            let g = geometry(layout);
            for (i, a) in g.elements.iter().enumerate() {
                for b in &g.elements[i + 1..] {
                    let (a0, a1, a2, a3) = a.shape.bounds();
                    let (b0, b1, b2, b3) = b.shape.bounds();
                    let overlap_x = a0.max(b0) < a2.min(b2) - 2.5;
                    let overlap_y = a1.max(b1) < a3.min(b3) - 2.5;
                    let dpad_pair = matches!(
                        (a.control, b.control),
                        (Control::Button(x), Control::Button(y)) if x.is_dpad() && y.is_dpad()
                    );
                    assert!(
                        !(overlap_x && overlap_y) || dpad_pair,
                        "{layout:?}: {:?} vs {:?}",
                        a.control,
                        b.control
                    );
                }
            }
        }
    }

    #[test]
    fn illustration_has_no_shoulder_boxes_or_dpad_arms() {
        // FR-001-12
        let i = illustration();
        let g = geometry(LayoutKind::Generic);
        for e in &g.elements {
            let hidden = match e.control {
                Control::Trigger(_) => true,
                Control::Button(b) => {
                    b.is_dpad() || matches!(b, Button::LeftBumper | Button::RightBumper)
                }
                Control::Stick(_) => false,
            };
            assert_eq!(i.outlines.contains(&e.shape), !hidden, "{:?}", e.control);
        }
        // The shoulders only peek out above the body.
        let (_, body_top, _, _) = path_bounds(&i.body);
        for s in &i.shoulders {
            let (_, top, _, bottom) = path_bounds(s);
            assert!(top < body_top && body_top - top < 15.0 && bottom > body_top);
        }
    }

    #[test]
    fn fit_preserves_aspect_and_centres() {
        // FR-003-01
        let f = Fit::new(0.0, 0.0, 960.0, 1000.0, 0.0);
        assert!((f.scale - 2.0).abs() < 1e-5);
        assert!(f.dx.abs() < 1e-5);
        assert!((f.dy - (1000.0 - 660.0) / 2.0).abs() < 1e-4);
        assert_eq!(f.apply((10.0, 10.0)), (20.0, f.dy + 20.0));
        assert_eq!(Fit::new(0.0, 0.0, -5.0, 10.0, 0.0).scale, 0.0);
    }

    #[test]
    fn stick_cap_moves_with_y_up() {
        // FR-003-06
        let c = stick_cap((100.0, 100.0), 30.0, 1.0, 1.0);
        assert!(c.0 > 100.0 && c.1 < 100.0);
        let clamped = stick_cap((0.0, 0.0), 10.0, 9.0, 0.0);
        assert!((clamped.0 - 10.0 * (1.0 - STICK_CAP_RATIO)).abs() < 1e-5);
    }

    /// Dev tool: `just preview-geometry` writes one SVG per layout so drawings can be
    /// reviewed (by humans or agents) without opening the app.
    #[test]
    fn export_svg_previews_when_requested() {
        let Ok(dir) = std::env::var("GAMEPAD_PREVIEW_DIR") else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();
        let open = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {VIEW_W} {VIEW_H}" width="960" height="660"><rect width="100%" height="100%" fill="#15181d"/><g fill="none" stroke="#8b93a1" stroke-width="2" stroke-linejoin="round">"##
        );
        let path_svg = |cmds: &[Cmd]| {
            let mut d = String::new();
            for cmd in cmds {
                match cmd {
                    Cmd::Move((x, y)) => d += &format!("M{x} {y} "),
                    Cmd::Line((x, y)) => d += &format!("L{x} {y} "),
                    Cmd::Cubic((a, b), (c, e), (x, y)) => {
                        d += &format!("C{a} {b} {c} {e} {x} {y} ")
                    }
                    Cmd::Close => d += "Z",
                }
            }
            format!(r##"<path d="{d}" fill="#191c22"/>"##)
        };
        let shape_svg = |s: &Shape| match s {
            Shape::Circle((x, y), r) => format!(r#"<circle cx="{x}" cy="{y}" r="{r}"/>"#),
            Shape::RoundRect(x, y, w, h, r) => {
                format!(r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>"#)
            }
            Shape::Polygon(pts) => {
                let pts: Vec<String> = pts.iter().map(|(x, y)| format!("{x},{y}")).collect();
                format!(r#"<polygon points="{}"/>"#, pts.join(" "))
            }
        };
        for layout in LayoutKind::ALL {
            let g = geometry(layout);
            let mut svg = open.clone() + &path_svg(&g.body);
            for deco in &g.decorations {
                svg += &shape_svg(deco);
            }
            // The arms of a d-pad cross are only painted when pressed.
            let is_arm = |e: &Element| matches!((e.control, &e.shape), (Control::Button(b), Shape::RoundRect(..)) if b.is_dpad());
            for e in g.elements.iter().filter(|e| !is_arm(e)) {
                svg += &shape_svg(&e.shape);
            }
            svg += "</g></svg>";
            std::fs::write(format!("{dir}/{layout:?}.svg"), svg).unwrap();
        }
        let i = illustration();
        let mut svg = open;
        for path in i.shoulders.iter().chain(std::iter::once(&i.body)) {
            svg += &path_svg(path);
        }
        for shape in &i.outlines {
            svg += &shape_svg(shape);
        }
        svg += "</g></svg>";
        std::fs::write(format!("{dir}/EmptyState.svg"), svg).unwrap();
    }

    #[test]
    fn trigger_opacity_follows_the_value() {
        // FR-003-12
        assert_eq!(trigger_opacity(0.0), 0.0);
        assert_eq!(trigger_opacity(0.37), 0.37);
        assert_eq!(trigger_opacity(1.0), 1.0);
        assert_eq!(trigger_opacity(2.0), 1.0);
        assert_eq!(trigger_opacity(-1.0), 0.0);
    }
}
