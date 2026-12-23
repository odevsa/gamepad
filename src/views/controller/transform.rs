//! Pure maths between the view box of a drawing and the screen (spec 003).

use gamepad_core::layout::{Pt, STICK_CAP_RATIO, VIEW_H, VIEW_W};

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
