//! Buttons, axes and live input state (spec 002).
//!
//! Core owns its own naming: bumpers are `LeftBumper`/`RightBumper` and analog
//! triggers are `LeftTrigger`/`RightTrigger` (FR-002-05). Values live in fixed
//! arrays indexed by enum, so updates never allocate or hash (FR-002-09).

use crate::device::{DeviceId, DeviceInfo, PowerState};
use crate::raw::RawControls;

/// Monotonic event time in microseconds, supplied by the input backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Timestamp(pub u64);

impl Timestamp {
    /// Builds a timestamp from milliseconds.
    pub const fn from_millis(ms: u64) -> Self {
        Timestamp(ms * 1_000)
    }

    /// Microseconds elapsed since `earlier` (saturating).
    pub const fn micros_since(self, earlier: Timestamp) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

/// A 2D vector, used for stick positions.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    /// Horizontal component, positive = right.
    pub x: f32,
    /// Vertical component, positive = up.
    pub y: f32,
}

impl Vec2 {
    /// Origin.
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    /// New vector.
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }

    /// Euclidean length.
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// Angle in radians, `atan2(y, x)` in `(-π, π]`.
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }
}

/// Left or right side of the controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Left.
    Left,
    /// Right.
    Right,
}

impl Side {
    /// Both sides.
    pub const ALL: [Side; 2] = [Side::Left, Side::Right];

    /// Array index.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// An analog stick.
pub type Stick = Side;

macro_rules! indexed_enum {
    ($(#[$meta:meta])* $name:ident { $( $(#[$vmeta:meta])* $variant:ident ),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $( $(#[$vmeta])* $variant ),* }

        impl $name {
            /// Every variant, in index order.
            pub const ALL: &'static [$name] = &[ $( $name::$variant ),* ];
            /// Number of variants.
            pub const COUNT: usize = $name::ALL.len();
            /// Array index of the variant.
            pub const fn index(self) -> usize { self as usize }
        }
    };
}

indexed_enum! {
    /// A logical gamepad button, named by position (SDL convention).
    Button {
        /// Bottom face button (Xbox A, PlayStation cross, Nintendo B).
        South,
        /// Right face button (Xbox B, PlayStation circle, Nintendo A).
        East,
        /// Left face button (Xbox X, PlayStation square, Nintendo Y).
        West,
        /// Top face button (Xbox Y, PlayStation triangle, Nintendo X).
        North,
        /// Left shoulder bumper (LB / L1 / L).
        LeftBumper,
        /// Right shoulder bumper (RB / R1 / R).
        RightBumper,
        /// Left analog trigger (LT / L2 / ZL).
        LeftTrigger,
        /// Right analog trigger (RT / R2 / ZR).
        RightTrigger,
        /// Left menu button (View / Create / −).
        Select,
        /// Right menu button (Menu / Options / +).
        Start,
        /// Guide / PS / Home button.
        Mode,
        /// Left stick click.
        LeftStick,
        /// Right stick click.
        RightStick,
        /// D-pad up.
        DPadUp,
        /// D-pad down.
        DPadDown,
        /// D-pad left.
        DPadLeft,
        /// D-pad right.
        DPadRight,
        /// Capture / Share button (SDL `misc1`), apart from Home / Guide (FR-008-17).
        Capture,
    }
}

indexed_enum! {
    /// A logical analog axis.
    Axis {
        /// Left stick horizontal, positive = right.
        LeftStickX,
        /// Left stick vertical, positive = up.
        LeftStickY,
        /// Right stick horizontal.
        RightStickX,
        /// Right stick vertical.
        RightStickY,
        /// Left trigger as an axis, `-1` released … `1` fully pressed.
        LeftTriggerAxis,
        /// Right trigger as an axis.
        RightTriggerAxis,
    }
}

impl Button {
    /// Threshold at or above which a button counts as pressed (FR-002-08).
    pub const PRESS_THRESHOLD: f32 = 0.5;

    /// The trigger button of a side.
    pub const fn trigger(side: Side) -> Button {
        match side {
            Side::Left => Button::LeftTrigger,
            Side::Right => Button::RightTrigger,
        }
    }

    /// The stick-click button of a side.
    pub const fn stick_click(side: Side) -> Button {
        match side {
            Side::Left => Button::LeftStick,
            Side::Right => Button::RightStick,
        }
    }

    /// Whether this is one of the four d-pad directions.
    pub const fn is_dpad(self) -> bool {
        matches!(
            self,
            Button::DPadUp | Button::DPadDown | Button::DPadLeft | Button::DPadRight
        )
    }
}

impl Axis {
    /// X and Y axes of a stick.
    pub const fn stick(side: Side) -> (Axis, Axis) {
        match side {
            Side::Left => (Axis::LeftStickX, Axis::LeftStickY),
            Side::Right => (Axis::RightStickX, Axis::RightStickY),
        }
    }

    /// Trigger axis of a side.
    pub const fn trigger(side: Side) -> Axis {
        match side {
            Side::Left => Axis::LeftTriggerAxis,
            Side::Right => Axis::RightTriggerAxis,
        }
    }
}

/// Where the value of a trigger comes from (FR-002-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum TriggerSource {
    /// Nothing reported yet.
    #[default]
    None,
    /// The device reports the trigger as an analog button.
    Button,
    /// The device reports the trigger only as an axis.
    Axis,
}

/// A press/release edge detected while applying a button value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Crossed the threshold upwards.
    Pressed,
    /// Crossed the threshold downwards.
    Released,
}

impl Edge {
    /// Edge between two pressed states, `None` when nothing changed.
    pub(crate) const fn between(was: bool, is: bool) -> Option<Edge> {
        match (was, is) {
            (false, true) => Some(Edge::Pressed),
            (true, false) => Some(Edge::Released),
            _ => None,
        }
    }
}

/// Live input values of one device.
#[derive(Debug, Clone, PartialEq)]
pub struct InputState {
    buttons: [f32; Button::COUNT],
    axes: [f32; Axis::COUNT],
    trigger_source: [TriggerSource; 2],
}

impl Default for InputState {
    fn default() -> Self {
        let mut axes = [0.0; Axis::COUNT];
        axes[Axis::LeftTriggerAxis.index()] = -1.0;
        axes[Axis::RightTriggerAxis.index()] = -1.0;
        Self {
            buttons: [0.0; Button::COUNT],
            axes,
            trigger_source: [TriggerSource::None; 2],
        }
    }
}

impl InputState {
    /// Sets a button value (clamped to `0..=1`) and returns the press/release edge, if any.
    pub fn set_button(&mut self, button: Button, value: f32) -> Option<Edge> {
        let value = sanitize(value).clamp(0.0, 1.0);
        let slot = &mut self.buttons[button.index()];
        let was = *slot >= Button::PRESS_THRESHOLD;
        *slot = value;
        if let Some(side) = trigger_side(button) {
            self.trigger_source[side.index()] = TriggerSource::Button;
        }
        let is = value >= Button::PRESS_THRESHOLD;
        Edge::between(was, is)
    }

    /// Sets an axis value (clamped to `-1..=1`, FR-002-07). A trigger axis also
    /// drives the trigger button when the device never reported the button, and
    /// returns its edge.
    pub fn set_axis(&mut self, axis: Axis, value: f32) -> Option<Edge> {
        let value = sanitize(value).clamp(-1.0, 1.0);
        self.axes[axis.index()] = value;
        let side = match axis {
            Axis::LeftTriggerAxis => Side::Left,
            Axis::RightTriggerAxis => Side::Right,
            _ => return None,
        };
        if self.trigger_source[side.index()] == TriggerSource::Button {
            return None;
        }
        self.trigger_source[side.index()] = TriggerSource::Axis;
        let button = Button::trigger(side);
        let slot = &mut self.buttons[button.index()];
        let was = *slot >= Button::PRESS_THRESHOLD;
        *slot = (value + 1.0) / 2.0;
        let is = *slot >= Button::PRESS_THRESHOLD;
        Edge::between(was, is)
    }

    /// Raw value of a button in `0..=1`.
    pub fn button(&self, button: Button) -> f32 {
        self.buttons[button.index()]
    }

    /// Whether a button is pressed (FR-002-08).
    pub fn pressed(&self, button: Button) -> bool {
        self.button(button) >= Button::PRESS_THRESHOLD
    }

    /// Raw value of an axis in `-1..=1`.
    pub fn axis(&self, axis: Axis) -> f32 {
        self.axes[axis.index()]
    }

    /// Raw stick position (Y up).
    pub fn stick(&self, side: Stick) -> Vec2 {
        let (x, y) = Axis::stick(side);
        Vec2::new(self.axis(x), self.axis(y))
    }

    /// Trigger value in `0..=1`, rest = 0 (FR-002-06).
    pub fn trigger(&self, side: Side) -> f32 {
        self.button(Button::trigger(side))
    }
}

fn trigger_side(button: Button) -> Option<Side> {
    match button {
        Button::LeftTrigger => Some(Side::Left),
        Button::RightTrigger => Some(Side::Right),
        _ => None,
    }
}

pub(crate) fn sanitize(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

/// An event produced by the input backend (infra) and consumed by the reducer.
#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    /// A device appeared (or its info changed).
    Connected {
        /// Runtime id.
        id: DeviceId,
        /// Metadata.
        info: DeviceInfo,
        /// Event time.
        at: Timestamp,
    },
    /// A device disappeared.
    Disconnected {
        /// Runtime id.
        id: DeviceId,
        /// Event time.
        at: Timestamp,
    },
    /// A button value changed.
    Button {
        /// Runtime id.
        id: DeviceId,
        /// Logical button.
        button: Button,
        /// New value `0..=1`.
        value: f32,
        /// Event time.
        at: Timestamp,
    },
    /// An axis value changed.
    Axis {
        /// Runtime id.
        id: DeviceId,
        /// Logical axis.
        axis: Axis,
        /// New value `-1..=1`.
        value: f32,
        /// Event time.
        at: Timestamp,
    },
    /// The raw controls of an unrecognised device, sent once after `Connected`
    /// (FR-002-14).
    RawControls {
        /// Runtime id.
        id: DeviceId,
        /// Declared controls with their current values.
        controls: RawControls,
    },
    /// A raw button value changed.
    RawButton {
        /// Runtime id.
        id: DeviceId,
        /// Platform event code.
        code: u32,
        /// New value `0..=1`.
        value: f32,
        /// Event time.
        at: Timestamp,
    },
    /// A raw axis value changed.
    RawAxis {
        /// Runtime id.
        id: DeviceId,
        /// Platform event code.
        code: u32,
        /// New value `-1..=1`.
        value: f32,
        /// Event time.
        at: Timestamp,
    },
    /// Power information refreshed.
    Power {
        /// Runtime id.
        id: DeviceId,
        /// New power state.
        power: PowerState,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx_eq;

    #[test]
    fn enum_indices_match_all_order() {
        // FR-002-09
        for (i, b) in Button::ALL.iter().enumerate() {
            assert_eq!(b.index(), i);
        }
        for (i, a) in Axis::ALL.iter().enumerate() {
            assert_eq!(a.index(), i);
        }
    }

    #[test]
    fn press_threshold_is_half() {
        // FR-002-08
        let mut s = InputState::default();
        assert_eq!(s.set_button(Button::South, 0.49), None);
        assert!(!s.pressed(Button::South));
        assert_eq!(s.set_button(Button::South, 0.5), Some(Edge::Pressed));
        assert!(s.pressed(Button::South));
        assert_eq!(s.set_button(Button::South, 0.0), Some(Edge::Released));
    }

    #[test]
    fn analog_trigger_button_value_is_used() {
        // FR-002-06 (BUG-03)
        let mut s = InputState::default();
        s.set_button(Button::LeftTrigger, 0.37);
        assert!(approx_eq(s.trigger(Side::Left), 0.37));
    }

    #[test]
    fn trigger_axis_fallback_maps_to_unit_range() {
        // FR-002-06 (BUG-04)
        let mut s = InputState::default();
        assert!(approx_eq(s.trigger(Side::Right), 0.0), "rest is 0");
        s.set_axis(Axis::RightTriggerAxis, -1.0);
        assert!(approx_eq(s.trigger(Side::Right), 0.0));
        s.set_axis(Axis::RightTriggerAxis, 0.0);
        assert!(approx_eq(s.trigger(Side::Right), 0.5));
        assert_eq!(
            s.set_axis(Axis::RightTriggerAxis, 1.0),
            None,
            "already pressed at 0.5"
        );
        assert!(approx_eq(s.trigger(Side::Right), 1.0));
    }

    #[test]
    fn trigger_axis_reports_edges() {
        // FR-002-06
        let mut s = InputState::default();
        assert_eq!(s.set_axis(Axis::LeftTriggerAxis, 0.8), Some(Edge::Pressed));
        assert_eq!(
            s.set_axis(Axis::LeftTriggerAxis, -1.0),
            Some(Edge::Released)
        );
    }

    #[test]
    fn button_source_wins_over_axis() {
        // FR-002-06
        let mut s = InputState::default();
        s.set_button(Button::LeftTrigger, 0.2);
        s.set_axis(Axis::LeftTriggerAxis, 1.0);
        assert!(approx_eq(s.trigger(Side::Left), 0.2));
    }

    #[test]
    fn values_are_clamped_and_sanitized() {
        // FR-002-07
        let mut s = InputState::default();
        s.set_axis(Axis::LeftStickX, 3.0);
        s.set_axis(Axis::LeftStickY, f32::NAN);
        s.set_button(Button::North, -2.0);
        assert!(approx_eq(s.axis(Axis::LeftStickX), 1.0));
        assert!(approx_eq(s.axis(Axis::LeftStickY), 0.0));
        assert!(approx_eq(s.button(Button::North), 0.0));
    }

    #[test]
    fn stick_vector_has_y_up() {
        // FR-002-07
        let mut s = InputState::default();
        s.set_axis(Axis::RightStickX, 0.25);
        s.set_axis(Axis::RightStickY, 0.75);
        assert_eq!(s.stick(Side::Right), Vec2::new(0.25, 0.75));
    }

    #[test]
    fn timestamps() {
        // FR-002-11
        assert_eq!(
            Timestamp::from_millis(2).micros_since(Timestamp(500)),
            1_500
        );
        assert_eq!(Timestamp(1).micros_since(Timestamp(5)), 0);
    }
}
