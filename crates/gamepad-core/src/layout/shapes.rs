//! Drawing vocabulary shared by every layout (spec 003, ADR-0010): the geometry types
//! and the parts most pads are made of. Pure data, no layout-specific numbers.
//!
//! Coordinates live in a virtual view box of [`VIEW_W`] × [`VIEW_H`] units.

use crate::{Button, Side};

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
pub(super) fn path_bounds(cmds: &[Cmd]) -> (f32, f32, f32, f32) {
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

    /// The same shape moved `dx` to the right.
    pub(super) fn shifted(self, dx: f32) -> Self {
        match self {
            Shape::Circle((x, y), r) => Shape::Circle((x + dx, y), r),
            Shape::RoundRect(x, y, w, h, r) => Shape::RoundRect(x + dx, y, w, h, r),
            Shape::Polygon(pts) => {
                Shape::Polygon(pts.into_iter().map(|(x, y)| (x + dx, y)).collect())
            }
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

/// Mirrors a point to the other half of the view box.
pub(super) fn mirror(p: Pt) -> Pt {
    (VIEW_W - p.0, p.1)
}

/// Builds a symmetric body from its left half, given as cubic segments from the
/// top centre to the bottom centre.
pub(super) fn symmetric_body(top: Pt, left_half: &[(Pt, Pt, Pt)]) -> Vec<Cmd> {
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

/// D-pad arm width and length (from the centre square).
const DPAD_W: f32 = 17.0;
const DPAD_L: f32 = 19.0;

/// Outline of the whole d-pad cross (decoration, stroked once: no inner seams).
fn dpad_cross(center: Pt) -> Shape {
    cross(center, DPAD_W / 2.0, DPAD_L)
}

/// A cross with arms `2 * h` wide that reach `l` beyond the centre square.
pub(super) fn cross((cx, cy): Pt, h: f32, l: f32) -> Shape {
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

/// A complete pad with the usual controls: cluster positions, outline and extras.
/// Drawings that need other shapes build their [`Geometry`] themselves.
pub(super) struct FullPad {
    pub left_stick: Pt,
    pub right_stick: Pt,
    pub dpad: Pt,
    pub face: Pt,
    pub select: Pt,
    pub start: Pt,
    pub mode: Pt,
    pub mode_radius: f32,
    /// Width and height of the select/start pills.
    pub menu: (f32, f32),
    /// Centre x and top y of the left trigger; its bumper hangs below it.
    pub shoulder: Pt,
    pub bumper_width: f32,
    /// Body outline.
    pub body: Vec<Cmd>,
    /// Decorations besides the d-pad cross.
    pub extras: Vec<Shape>,
}

/// Builds the drawing of a [`FullPad`].
pub(super) fn full_pad(p: FullPad) -> Geometry {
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
    decorations.extend(p.extras);

    Geometry {
        body: p.body,
        decorations,
        elements,
    }
}
