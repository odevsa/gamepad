//! Domain and application layer of Gamepad.
//!
//! Pure Rust: no gpui, no gilrs, no filesystem, no threads, no clocks
//! (docs/architecture/overview.md §2). Time is passed in as [`Timestamp`].
//!
//! * [`input`]: buttons, axes and the live [`InputState`] of a device (spec 002).
//! * [`device`]: device identity and metadata (spec 001).
//! * [`layout`]: controller families, labels and detection rules (spec 008).
//! * [`diagnostics`]: deadzones, circularity, drift (spec 004).
//! * [`raw`]: numbered axes and buttons of unrecognised devices (spec 002).
//! * [`settings`]: the persisted user settings model (spec 007).
//! * [`state`]: [`AppState`], the single source of truth, and its reducer.

pub mod device;
pub mod diagnostics;
pub mod event_log;
pub mod input;
pub mod layout;
pub mod rate;
pub mod raw;
pub mod settings;
pub mod state;

pub use device::{Bus, Connection, DeviceId, DeviceInfo, Guid, PowerState};
pub use input::{Axis, Button, InputEvent, InputState, Side, Stick, Timestamp, Vec2};
pub use layout::LayoutKind;
pub use settings::Settings;
pub use state::{Action, AppState, Effect, Tab};

/// Float comparison helper for tests (epsilon 1e-5).
#[cfg(test)]
pub(crate) fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}
