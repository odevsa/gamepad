//! Surfaces (FR-010-03).

use crate::icon::{Icon, IconName};
use crate::theme::ActiveTheme;
use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder, px,
};

/// A bordered panel with an optional header (icon, title, trailing actions).
#[derive(IntoElement)]
pub struct Card {
    title: Option<SharedString>,
    icon: Option<IconName>,
    actions: Vec<AnyElement>,
    children: Vec<AnyElement>,
    padded: bool,
    grow: bool,
}

impl Card {
    /// New card without header.
    pub fn new() -> Self {
        Self {
            title: None,
            icon: None,
            actions: Vec::new(),
            children: Vec::new(),
            padded: true,
            grow: false,
        }
    }

    /// Header title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Header icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Trailing header element (buttons, badges).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Remove body padding (for edge-to-edge content).
    pub fn flush(mut self) -> Self {
        self.padded = false;
        self
    }

    /// Fill the remaining space of a flex parent.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let c = &theme.colors;
        let has_header = self.title.is_some() || !self.actions.is_empty();
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .when(self.grow, |d| d.flex_1().min_h_0())
            .bg(c.surface)
            .border_1()
            .border_color(c.border)
            .rounded(px(theme.metrics.radius_lg))
            .overflow_hidden()
            .when(has_header, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(44.))
                        .px_4()
                        .flex_none()
                        .when_some(self.icon, |d, icon| d.child(Icon::new(icon).size(px(15.))))
                        .when_some(self.title, |d, title| {
                            d.child(
                                div()
                                    .flex_1()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c.text)
                                    .truncate()
                                    .child(title),
                            )
                        })
                        .children(self.actions),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .min_h_0()
                    .when(self.grow, |d| d.flex_1())
                    .when(self.padded, |d| {
                        d.px_4().pb_4().when(!has_header, |d| d.pt_4())
                    })
                    .children(self.children),
            )
    }
}
