//! Gamepad's component library on top of plain gpui (spec 010, ADR-0003).
//!
//! Components are domain-agnostic: they never import `gamepad-core`, take every
//! label as a [`gpui::SharedString`] from the caller and read every colour and
//! metric from the active [`theme::Theme`].
//!
//! ```ignore
//! use gamepad_ui::prelude::*;
//! Button::new("save", "Save").variant(ButtonVariant::Primary).on_click(|_, _, _| {});
//! ```

pub mod assets;
pub mod components;
pub mod font;
pub mod icon;
pub mod theme;

/// Everything a view usually needs.
pub mod prelude {
    pub use crate::components::*;
    pub use crate::icon::{Icon, IconName};
    pub use crate::theme::{ActiveTheme, Theme, tabular_numbers};
}
