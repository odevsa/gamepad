//! Structural helpers: divider, section header, empty state, list item (FR-010-03).

use super::{ClickHandler, persistent_focus};
use crate::icon::{Icon, IconName};
use crate::theme::ActiveTheme;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    div, prelude::FluentBuilder, px,
};

/// A 1 px horizontal rule.
#[derive(IntoElement, Default)]
pub struct Divider;

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .h(px(1.))
            .w_full()
            .flex_none()
            .bg(cx.theme().colors.border)
    }
}

/// Small section label with optional trailing elements (badges, buttons).
#[derive(IntoElement)]
pub struct SectionHeader {
    label: SharedString,
    actions: Vec<AnyElement>,
}

impl SectionHeader {
    /// New section header.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            actions: Vec::new(),
        }
    }

    /// Trailing element that acts on this section.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for SectionHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(cx.theme().colors.text_subtle)
                    .child(self.label),
            )
            .children(self.actions)
    }
}

/// Centered illustration + title + description, for designed empty states.
#[derive(IntoElement)]
pub struct EmptyState {
    illustration: Option<AnyElement>,
    title: SharedString,
    description: SharedString,
}

impl EmptyState {
    /// New empty state.
    pub fn new(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        Self {
            illustration: None,
            title: title.into(),
            description: description.into(),
        }
    }

    /// Element shown above the title.
    pub fn illustration(mut self, element: impl IntoElement) -> Self {
        self.illustration = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &cx.theme().colors;
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_8()
            .children(self.illustration)
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c.text)
                    .child(self.title),
            )
            .child(
                div()
                    .max_w(px(420.))
                    .text_sm()
                    .text_center()
                    .text_color(c.text_muted)
                    .child(self.description),
            )
    }
}

/// A selectable row with icon, title, subtitle and trailing element.
#[derive(IntoElement)]
pub struct ListItem {
    id: ElementId,
    icon: Option<IconName>,
    icon_size: Pixels,
    title: SharedString,
    subtitle: Option<SharedString>,
    trailing: Option<AnyElement>,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl ListItem {
    /// New list item.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            icon_size: px(18.),
            title: title.into(),
            subtitle: None,
            trailing: None,
            selected: false,
            on_click: None,
        }
    }

    /// Leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Icon size (defaults to 18 px, for single-line rows).
    pub fn icon_size(mut self, size: Pixels) -> Self {
        self.icon_size = size;
        self
    }

    /// Secondary line.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Trailing element.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Selected state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Click handler.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ListItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = persistent_focus(&self.id, window, cx);
        let theme = cx.theme();
        let c = &theme.colors;
        let (bg, title_color, icon_color) = if self.selected {
            (c.accent_soft, c.text, c.accent)
        } else {
            (gpui::transparent_black(), c.text, c.text_muted)
        };
        let hover = c.surface_raised;
        let ring = c.focus_ring;
        let selected = self.selected;
        let icon_size = self.icon_size;
        div()
            .id(self.id)
            .track_focus(&focus)
            .flex()
            .items_center()
            .gap_3()
            .w_full()
            .min_w_0()
            .px_3()
            .py_2()
            .rounded(px(theme.metrics.radius_md))
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(bg)
            .cursor_pointer()
            .when(!selected, |d| d.hover(move |s| s.bg(hover)))
            .focus_visible(move |s| s.border_color(ring))
            .when_some(self.icon, |d, icon| {
                d.child(Icon::new(icon).size(icon_size).color(icon_color))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(title_color)
                            .truncate()
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |d, s| {
                        d.child(
                            div()
                                .text_xs()
                                .text_color(c.text_subtle)
                                .truncate()
                                .child(s),
                        )
                    }),
            )
            .children(self.trailing)
            .when_some(self.on_click, |d, f| d.on_click(f))
    }
}
