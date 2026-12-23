//! Adapters (frameworks & drivers) of Gamepad. No gpui here (overview §2).
//!
//! * [`backend`]: the gilrs input thread (spec 002, 008, 009).
//! * [`settings_file`]: JSON settings repository (spec 007).
//! * [`paths`]: OS-specific config locations and user override files (spec 008).
//! * [`os`]: OS locale detection (spec 006).

pub mod backend;
mod convert;
mod late_access;
mod mappings;
pub mod os;
pub mod paths;
mod raw;
mod rumble;
pub mod settings_file;

pub use backend::{BackendHandle, spawn_backend};
pub use settings_file::JsonSettingsRepository;
