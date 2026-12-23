//! Text tooltips (FR-010-03).

use crate::theme::ActiveTheme;
use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};

/// A small floating label.
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    /// Builder for `.tooltip(..)` on interactive elements.
    pub fn text(
        text: impl Into<SharedString>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let text = text.into();
        move |_, cx| cx.new(|_| Tooltip { text: text.clone() }).into()
    }
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let c = &theme.colors;
        div()
            .font(crate::font::ui_font(cx))
            .px_2()
            .py_1()
            .rounded(px(theme.metrics.radius_sm))
            .bg(c.text)
            .text_color(c.surface)
            .text_xs()
            .shadow_md()
            .child(self.text.clone())
    }
}
