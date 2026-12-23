//! Keyboard shortcut chips (FR-010-03).

use crate::theme::ActiveTheme;
use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};

/// Renders a key combination such as `Ctrl + ,`.
#[derive(IntoElement)]
pub struct Kbd {
    keys: SharedString,
}

impl Kbd {
    /// New key chip.
    pub fn new(keys: impl Into<SharedString>) -> Self {
        Self { keys: keys.into() }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let c = &theme.colors;
        div()
            .flex_none()
            .px(px(6.))
            .h(px(22.))
            .flex()
            .items_center()
            .rounded(px(theme.metrics.radius_sm))
            .border_1()
            .border_color(c.border_strong)
            .bg(c.surface_raised)
            .text_xs()
            .text_color(c.text_muted)
            .child(self.keys)
    }
}
