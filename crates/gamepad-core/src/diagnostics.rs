//! Deadzones, circularity and drift (spec 004, ADR-0004). Pure `f32` maths.

use crate::input::Vec2;
use serde::{Deserialize, Serialize};

/// Inner/outer deadzone of one control (FR-004-03).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Deadzone {
    /// Values at or below this magnitude read as zero.
    pub inner: f32,
    /// Values at or above this magnitude read as full scale.
    pub outer: f32,
}

impl Deadzone {
    /// Allowed range of `inner`.
    pub const INNER_RANGE: (f32, f32) = (0.0, 0.5);
    /// Allowed range of `outer`.
    pub const OUTER_RANGE: (f32, f32) = (0.5, 1.0);
    /// Minimum `outer - inner`.
    pub const MIN_SPAN: f32 = 0.1;
    /// Default for sticks.
    pub const STICK_DEFAULT: Deadzone = Deadzone {
        inner: 0.05,
        outer: 1.0,
    };
    /// Default for triggers.
    pub const TRIGGER_DEFAULT: Deadzone = Deadzone {
        inner: 0.02,
        outer: 1.0,
    };

    /// Returns a valid deadzone: ranges clamped and span enforced by moving `inner`
    /// down when needed (FR-004-03).
    pub fn sanitized(self) -> Deadzone {
        let finite = |v: f32, d: f32| if v.is_finite() { v } else { d };
        let outer = finite(self.outer, 1.0).clamp(Self::OUTER_RANGE.0, Self::OUTER_RANGE.1);
        let inner = finite(self.inner, 0.0)
            .clamp(Self::INNER_RANGE.0, Self::INNER_RANGE.1)
            .min(outer - Self::MIN_SPAN);
        Deadzone { inner, outer }
    }

    /// Rescales a magnitude from `[inner, outer]` to `[0, 1]`.
    fn rescale(self, magnitude: f32) -> f32 {
        if magnitude <= self.inner {
            0.0
        } else {
            ((magnitude - self.inner) / (self.outer - self.inner)).min(1.0)
        }
    }

    /// Radial deadzone for a stick vector (FR-004-01, BUG-09, BUG-10).
    pub fn apply_radial(self, v: Vec2) -> Vec2 {
        let magnitude = v.length();
        let scaled = self.rescale(magnitude);
        if scaled == 0.0 {
            return Vec2::ZERO;
        }
        let k = scaled / magnitude;
        Vec2::new(v.x * k, v.y * k)
    }

    /// One-sided deadzone for a trigger in `0..=1` (FR-004-02, BUG-08).
    pub fn apply_linear(self, value: f32) -> f32 {
        self.rescale(value.clamp(0.0, 1.0))
    }
}

/// Circularity test over 72 angular sectors (FR-004-05).
#[derive(Debug, Clone, PartialEq)]
pub struct CircularityTracker {
    max_radius: [f32; Self::SECTORS],
}

impl Default for CircularityTracker {
    fn default() -> Self {
        Self {
            max_radius: [0.0; Self::SECTORS],
        }
    }
}

/// Result of a circularity test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CircularityResult {
    /// Not enough coverage yet; percentage of sectors visited (0–100).
    Collecting {
        /// Visited sectors in percent.
        coverage: f32,
    },
    /// Average absolute error in percent.
    Ready {
        /// Mean |r − 1| × 100 over visited sectors.
        error: f32,
    },
}

impl CircularityTracker {
    /// Number of angular sectors.
    pub const SECTORS: usize = 72;
    /// Minimum radius to count a sample (ignores the centre).
    pub const MIN_RADIUS: f32 = 0.5;
    /// Coverage needed before reporting an error.
    pub const READY_COVERAGE: f32 = 0.9;

    /// Records a raw stick sample.
    pub fn record(&mut self, v: Vec2) {
        let r = v.length();
        if r < Self::MIN_RADIUS || !r.is_finite() {
            return;
        }
        let i = Self::sector_of(v);
        if r > self.max_radius[i] {
            self.max_radius[i] = r;
        }
    }

    /// Sector index of a vector, `0..SECTORS`, counter-clockwise from +X.
    pub fn sector_of(v: Vec2) -> usize {
        let turns = v.angle().rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        ((turns * Self::SECTORS as f32) as usize).min(Self::SECTORS - 1)
    }

    /// Max radius per sector (0 = not visited), for plotting.
    pub fn radii(&self) -> &[f32; Self::SECTORS] {
        &self.max_radius
    }

    /// Fraction of visited sectors, `0..=1`.
    pub fn coverage(&self) -> f32 {
        self.max_radius.iter().filter(|r| **r > 0.0).count() as f32 / Self::SECTORS as f32
    }

    /// Current result (FR-004-05).
    pub fn result(&self) -> CircularityResult {
        let coverage = self.coverage();
        if coverage < Self::READY_COVERAGE {
            return CircularityResult::Collecting {
                coverage: coverage * 100.0,
            };
        }
        let visited: Vec<f32> = self
            .max_radius
            .iter()
            .copied()
            .filter(|r| *r > 0.0)
            .collect();
        let error = visited.iter().map(|r| (r - 1.0).abs()).sum::<f32>() / visited.len() as f32;
        CircularityResult::Ready {
            error: error * 100.0,
        }
    }

    /// Clears all samples (FR-004-06).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Drift status of a resting stick (FR-004-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftStatus {
    /// Resting offset within the inner deadzone.
    Ok,
    /// Resting offset beyond the inner deadzone.
    Drift,
}

/// Classifies the resting magnitude against the inner deadzone (FR-004-07).
pub fn drift_status(resting: Vec2, deadzone: Deadzone) -> DriftStatus {
    if resting.length() <= deadzone.inner {
        DriftStatus::Ok
    } else {
        DriftStatus::Drift
    }
}

/// Suggested inner deadzone for a resting offset (FR-004-08):
/// `clamp(ceil((drift × 1.25 + 0.02) × 100) / 100, 0, 0.5)`.
pub fn suggest_inner(resting: Vec2) -> f32 {
    let raw = resting.length() * 1.25 + 0.02;
    ((raw * 100.0 - 1e-4).ceil() / 100.0).clamp(Deadzone::INNER_RANGE.0, Deadzone::INNER_RANGE.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx_eq;

    const DZ: Deadzone = Deadzone {
        inner: 0.2,
        outer: 0.9,
    };

    #[test]
    fn radial_inside_deadzone_is_zero() {
        // FR-004-01
        assert_eq!(DZ.apply_radial(Vec2::new(0.1, 0.1)), Vec2::ZERO);
        assert_eq!(DZ.apply_radial(Vec2::ZERO), Vec2::ZERO);
    }

    #[test]
    fn radial_is_circular_not_square() {
        // FR-004-01 (BUG-10): (0.15, 0.15) has magnitude 0.212 > 0.2, so it passes.
        let out = DZ.apply_radial(Vec2::new(0.15, 0.15));
        assert!(out.length() > 0.0);
    }

    #[test]
    fn radial_rescales_without_jump() {
        // FR-004-01 (BUG-09)
        let just_outside = DZ.apply_radial(Vec2::new(0.2001, 0.0));
        assert!(just_outside.x < 0.001);
        let mid = DZ.apply_radial(Vec2::new(0.55, 0.0));
        assert!(approx_eq(mid.x, 0.5));
        let full = DZ.apply_radial(Vec2::new(0.0, 1.0));
        assert!(approx_eq(full.y, 1.0));
    }

    #[test]
    fn radial_preserves_direction() {
        // FR-004-01
        let v = Vec2::new(-0.3, 0.4);
        let out = DZ.apply_radial(v);
        assert!(approx_eq(out.angle(), v.angle()));
    }

    #[test]
    fn linear_is_one_sided() {
        // FR-004-02 (BUG-08)
        let dz = Deadzone {
            inner: 0.1,
            outer: 1.0,
        };
        assert!(approx_eq(dz.apply_linear(0.05), 0.0));
        assert!(approx_eq(dz.apply_linear(0.55), 0.5));
        assert!(approx_eq(dz.apply_linear(1.0), 1.0));
        assert!(approx_eq(dz.apply_linear(-0.5), 0.0));
    }

    #[test]
    fn sanitized_enforces_ranges_and_span() {
        // FR-004-03
        let d = Deadzone {
            inner: 0.9,
            outer: 0.55,
        }
        .sanitized();
        assert!(approx_eq(d.outer, 0.55));
        assert!(approx_eq(d.inner, 0.45));
        let d = Deadzone {
            inner: -1.0,
            outer: 3.0,
        }
        .sanitized();
        assert_eq!(
            d,
            Deadzone {
                inner: 0.0,
                outer: 1.0
            }
        );
        let d = Deadzone {
            inner: f32::NAN,
            outer: f32::NAN,
        }
        .sanitized();
        assert_eq!(
            d,
            Deadzone {
                inner: 0.0,
                outer: 1.0
            }
        );
    }

    #[test]
    fn defaults_match_spec() {
        // FR-004-03
        assert_eq!(
            Deadzone::STICK_DEFAULT,
            Deadzone {
                inner: 0.05,
                outer: 1.0
            }
        );
        assert_eq!(
            Deadzone::TRIGGER_DEFAULT,
            Deadzone {
                inner: 0.02,
                outer: 1.0
            }
        );
    }

    fn sweep(tracker: &mut CircularityTracker, radius: f32) {
        for i in 0..720 {
            let a = i as f32 / 720.0 * std::f32::consts::TAU;
            tracker.record(Vec2::new(a.cos() * radius, a.sin() * radius));
        }
    }

    #[test]
    fn circularity_needs_coverage() {
        // FR-004-05
        let mut t = CircularityTracker::default();
        t.record(Vec2::new(1.0, 0.0));
        match t.result() {
            CircularityResult::Collecting { coverage } => {
                assert!(approx_eq(coverage, 100.0 / 72.0))
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn circularity_of_perfect_circle_is_zero() {
        // FR-004-05
        let mut t = CircularityTracker::default();
        sweep(&mut t, 1.0);
        match t.result() {
            CircularityResult::Ready { error } => assert!(error < 0.01, "{error}"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn circularity_of_small_circle_reports_error() {
        // FR-004-05
        let mut t = CircularityTracker::default();
        sweep(&mut t, 0.9);
        match t.result() {
            CircularityResult::Ready { error } => assert!((error - 10.0).abs() < 0.01, "{error}"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn circularity_ignores_centre_and_resets() {
        // FR-004-05, FR-004-06
        let mut t = CircularityTracker::default();
        t.record(Vec2::new(0.1, 0.0));
        assert!(approx_eq(t.coverage(), 0.0));
        sweep(&mut t, 1.0);
        t.reset();
        assert!(approx_eq(t.coverage(), 0.0));
    }

    #[test]
    fn sectors_wrap_correctly() {
        // FR-004-05
        assert_eq!(CircularityTracker::sector_of(Vec2::new(1.0, 0.0)), 0);
        assert_eq!(CircularityTracker::sector_of(Vec2::new(0.0, 1.0)), 18);
        assert_eq!(CircularityTracker::sector_of(Vec2::new(-1.0, 0.0)), 36);
        assert_eq!(CircularityTracker::sector_of(Vec2::new(0.0, -1.0)), 54);
        assert_eq!(CircularityTracker::sector_of(Vec2::new(1.0, -1e-6)), 71);
    }

    #[test]
    fn drift_status_against_inner_deadzone() {
        // FR-004-07
        let dz = Deadzone::STICK_DEFAULT;
        assert_eq!(drift_status(Vec2::new(0.03, 0.0), dz), DriftStatus::Ok);
        assert_eq!(drift_status(Vec2::new(0.06, 0.0), dz), DriftStatus::Drift);
    }

    #[test]
    fn suggestion_formula() {
        // FR-004-08
        assert!(approx_eq(suggest_inner(Vec2::ZERO), 0.02));
        assert!(approx_eq(suggest_inner(Vec2::new(0.08, 0.0)), 0.12));
        assert!(approx_eq(suggest_inner(Vec2::new(0.081, 0.0)), 0.13));
        assert!(approx_eq(suggest_inner(Vec2::new(1.0, 0.0)), 0.5));
    }
}
