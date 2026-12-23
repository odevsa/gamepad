//! Dropdown select with a floating menu (FR-010-03).

use super::persistent_focus;
use crate::icon::{Icon, IconName};
use crate::theme::ActiveTheme;
use gpui::{
    App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, anchored, deferred, div,
    prelude::FluentBuilder, px,
};
use std::rc::Rc;
use std::sync::Arc;

/// Tallest menu before it scrolls; fits the minimum window and leaves the last
/// visible row cut, which hints that there is more.
const MENU_MAX_HEIGHT: f32 = 320.;

/// One option of a [`Select`].
#[derive(Debug, Clone)]
pub struct SelectOption {
    label: SharedString,
}

impl SelectOption {
    /// New option.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A button that opens a list of options.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    options: Vec<SelectOption>,
    selected: usize,
    icon: Option<IconName>,
    on_select: Option<SelectHandler>,
}

impl Select {
    /// New select with `selected` index.
    pub fn new(id: impl Into<ElementId>, options: Vec<SelectOption>, selected: usize) -> Self {
        Self {
            id: id.into(),
            options,
            selected,
            icon: None,
            on_select: None,
        }
    }

    /// Leading icon on the trigger.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Selection handler receiving the option index.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

fn set_open(open: &Entity<bool>, value: bool, cx: &mut App) {
    open.update(cx, |o, cx| {
        *o = value;
        cx.notify();
    });
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = persistent_focus(&self.id, window, cx);
        let open = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "open".into()),
            cx,
            |_, _| false,
        );
        let is_open = *open.read(cx);
        let theme = cx.theme().clone();
        let c = theme.colors;
        let current = self
            .options
            .get(self.selected)
            .map(|o| o.label.clone())
            .unwrap_or_default();

        let menu = {
            // The scroll container is a plain block: as a flex column it would shrink
            // its rows instead of scrolling.
            let mut rows = div().flex().flex_col().p_1().gap(px(2.));
            let menu = div()
                .id(ElementId::NamedChild(
                    Arc::new(self.id.clone()),
                    "menu".into(),
                ))
                .min_w(px(220.))
                .max_h(px(MENU_MAX_HEIGHT))
                .overflow_y_scroll()
                .rounded(px(theme.metrics.radius_md))
                .border_1()
                .border_color(c.border_strong)
                .bg(c.surface)
                .shadow_lg()
                .occlude();
            for (index, option) in self.options.iter().enumerate() {
                let handler = self.on_select.clone();
                let open = open.clone();
                let active = index == self.selected;
                let hover = c.surface_raised;
                rows = rows.child(
                    div()
                        .id(ElementId::NamedChild(
                            Arc::new(self.id.clone()),
                            index.to_string().into(),
                        ))
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(32.))
                        .px_2()
                        .rounded(px(theme.metrics.radius_sm))
                        .text_sm()
                        .text_color(c.text)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .child(div().flex_1().child(option.label.clone()))
                        .when(active, |d| {
                            d.child(Icon::new(IconName::Check).size(px(14.)).color(c.accent))
                        })
                        .on_click(move |_, window, cx| {
                            set_open(&open, false, cx);
                            if let Some(handler) = &handler {
                                handler(index, window, cx);
                            }
                        }),
                );
            }
            let close = open.clone();
            menu.child(rows)
                .on_mouse_down_out(move |_, _, cx| set_open(&close, false, cx))
        };

        let ring = c.focus_ring;
        let hover = c.surface_raised;
        let toggle = open.clone();
        div()
            .relative()
            .flex_none()
            .child(
                div()
                    .id(self.id.clone())
                    .track_focus(&focus)
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(34.))
                    .min_w(px(220.))
                    .px_3()
                    .rounded(px(theme.metrics.radius_md))
                    .border_1()
                    .border_color(if is_open { c.accent } else { c.border_strong })
                    .bg(c.surface)
                    .text_sm()
                    .text_color(c.text)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .focus_visible(move |s| s.border_color(ring))
                    .when_some(self.icon, |d, icon| d.child(Icon::new(icon).size(px(15.))))
                    .child(div().flex_1().truncate().child(current))
                    .child(Icon::new(IconName::ChevronDown).size(px(14.)))
                    .on_click(move |_, _, cx| set_open(&toggle, !is_open, cx)),
            )
            .when(is_open, |d| {
                d.child(
                    div().absolute().top_full().left_0().child(
                        deferred(
                            anchored()
                                .offset(gpui::point(px(0.), px(4.)))
                                .snap_to_window_with_margin(px(8.))
                                .child(menu),
                        )
                        .priority(1),
                    ),
                )
            })
    }
}
