//! The drawing of the empty state, derived from the generic layout (FR-001-12).

use super::LayoutKind;
use super::shapes::{Cmd, Control, Pt, STICK_CAP_RATIO, Shape, mirror};
use crate::Button;
use std::sync::LazyLock;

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
    let g = LayoutKind::Generic.geometry();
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

#[cfg(test)]
mod tests {
    use super::super::shapes::path_bounds;
    use super::*;

    #[test]
    fn illustration_has_no_shoulder_boxes_or_dpad_arms() {
        // FR-001-12
        let i = illustration();
        let g = LayoutKind::Generic.geometry();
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
}
