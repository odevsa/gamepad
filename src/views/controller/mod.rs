//! The line-art controller (spec 003): pure transforms + gpui painter.

pub mod painter;
pub mod plot;
pub mod transform;

pub use painter::{Snapshot, controller, empty_illustration};
