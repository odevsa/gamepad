//! The component set (FR-010-03). Add components with the `add-ui-component` skill.

mod badge;
mod button;
mod card;
mod kbd;
mod layout;
mod progress;
mod segmented;
mod select;
mod slider;
mod tooltip;
mod window;

pub use badge::{Badge, BadgeTone};
pub use button::{Button, ButtonSize, ButtonVariant, IconButton};
pub use card::Card;
pub use kbd::Kbd;
pub use layout::{Divider, EmptyState, ListItem, SectionHeader};
pub use progress::ProgressBar;
pub use segmented::{Segment, SegmentedControl};
pub use select::{Select, SelectOption};
pub use slider::{Slider, fraction_at, snap, value_fraction};
pub use tooltip::Tooltip;
pub use window::{TitleBar, WindowFrame, window_corners};

use gpui::{App, ElementId, FocusHandle, Window};
use std::sync::Arc;

/// A focus handle that persists across frames for the element `id` (FR-010-04).
pub(crate) fn persistent_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    let key = ElementId::NamedChild(Arc::new(id.clone()), "focus".into());
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// Click handler type shared by components.
pub type ClickHandler = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static>;
