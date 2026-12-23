//! The line-art controller (spec 003): pure geometry + gpui painter.

pub mod geometry;
pub mod painter;
pub mod plot;

pub use painter::{Snapshot, controller, empty_illustration};
