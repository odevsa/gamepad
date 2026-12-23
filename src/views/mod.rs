//! Screens. Views read `&AppState` and send `Action`s through [`crate::app::Dispatch`];
//! they never call infra, never hold copies of state, never use literals for text
//! or colour (docs/conventions/ui.md).

pub mod controller;
mod diagnostics;
pub mod format;
mod header;
mod raw;
mod settings;
mod shell;
mod sidebar;
mod tester;
