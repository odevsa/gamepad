//! Segmented control, also used as tabs (FR-010-03).

use super::persistent_focus;
use crate::icon::{Icon, IconName};
use crate::theme::ActiveTheme;
use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use std::rc::Rc;

/// One option of a [`SegmentedControl`].
pub struct Segment {
    label: SharedString,
    icon: Option<IconName>,
}

impl Segment {
    /// Text segment.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    /// Leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row of mutually exclusive options.
///
/// ```ignore
/// SegmentedControl::new("tabs", vec![Segment::new("Tester"), Segment::new("Diagnostics")], 0)
///     .on_select(|index, window, cx| { /* … */ })
/// ```
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    segments: Vec<Segment>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

impl SegmentedControl {
    /// New control with `selected` index.
    pub fn new(id: impl Into<ElementId>, segments: Vec<Segment>, selected: usize) -> Self {
        Self {
            id: id.into(),
            segments,
            selected,
            on_select: None,
        }
    }

    /// Selection handler receiving the segment index.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let c = theme.colors;
        let mut row = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .p(px(3.))
            .rounded(px(theme.metrics.radius_md + 2.))
            .bg(c.surface_raised);
        for (index, segment) in self.segments.into_iter().enumerate() {
            let id = ElementId::NamedChild(
                std::sync::Arc::new(self.id.clone()),
                index.to_string().into(),
            );
            let focus = persistent_focus(&id, window, cx);
            let active = index == self.selected;
            let handler = self.on_select.clone();
            let fg = if active { c.text } else { c.text_muted };
            let ring = c.focus_ring;
            let hover = c.text;
            row = row.child(
                div()
                    .id(id)
                    .track_focus(&focus)
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(28.))
                    .px_3()
                    .rounded(px(theme.metrics.radius_sm + 1.))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(fg)
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .when(active, |d| d.bg(c.surface).shadow_sm())
                    .when(!active, |d| d.hover(move |s| s.text_color(hover)))
                    .focus_visible(move |s| s.border_color(ring))
                    .when_some(segment.icon, |d, icon| {
                        d.child(Icon::new(icon).size(px(14.)).color(fg))
                    })
                    .child(segment.label)
                    .when_some(handler, |d, handler| {
                        d.on_click(move |_, window, cx| handler(index, window, cx))
                    }),
            );
        }
        row
    }
}
