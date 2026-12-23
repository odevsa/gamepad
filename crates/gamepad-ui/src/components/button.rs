//! Buttons (FR-010-03, FR-010-04).

use super::{ClickHandler, persistent_focus};
use crate::icon::{Icon, IconName};
use crate::theme::ActiveTheme;
use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

/// Visual emphasis of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Filled accent: the main action of a view.
    Primary,
    /// Bordered neutral.
    #[default]
    Secondary,
    /// Text only, background on hover.
    Ghost,
    /// Destructive action.
    Danger,
}

/// Button height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// 28 px.
    Small,
    /// 34 px.
    #[default]
    Medium,
}

/// A text button with an optional leading icon.
///
/// ```ignore
/// Button::new("suggest", t(TextKey::Suggest)).icon(IconName::Sparkles).on_click(|_, _, _| {})
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    full_width: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// New secondary, medium button.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            full_width: false,
            on_click: None,
        }
    }

    /// Leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Visual variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Stretch to the parent's width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Click (mouse, Enter or Space when focused).
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = persistent_focus(&self.id, window, cx);
        let theme = cx.theme();
        let c = &theme.colors;
        let (bg, fg, hover, border) = match self.variant {
            ButtonVariant::Primary => (c.accent, c.accent_fg, c.accent_hover, c.accent),
            ButtonVariant::Secondary => (c.surface, c.text, c.surface_raised, c.border_strong),
            ButtonVariant::Ghost => (
                gpui::transparent_black(),
                c.text_muted,
                c.surface_raised,
                gpui::transparent_black(),
            ),
            ButtonVariant::Danger => (c.surface, c.danger, c.surface_raised, c.border_strong),
        };
        let height = match self.size {
            ButtonSize::Small => px(28.),
            ButtonSize::Medium => px(34.),
        };
        let ring = c.focus_ring;
        div()
            .id(self.id)
            .track_focus(&focus)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .h(height)
            .px(if self.size == ButtonSize::Small {
                px(10.)
            } else {
                px(14.)
            })
            .rounded(px(theme.metrics.radius_md))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when(self.full_width, |d| d.w_full())
            .focus_visible(move |s| s.border_color(ring).shadow_none())
            .when(self.disabled, |d| d.opacity(0.45))
            .when(!self.disabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .active(|s| s.opacity(0.85))
            })
            .when_some(self.icon, |d, icon| {
                d.child(Icon::new(icon).size(px(15.)).color(fg))
            })
            .child(self.label)
            .when_some(self.on_click.filter(|_| !self.disabled), |d, f| {
                d.on_click(f)
            })
    }
}

/// A square icon-only button with an accessible tooltip label.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: IconName,
    label: SharedString,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl IconButton {
    /// New icon button; `label` is shown as tooltip.
    pub fn new(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            selected: false,
            on_click: None,
        }
    }

    /// Highlighted (e.g. the current view).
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

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = persistent_focus(&self.id, window, cx);
        let theme = cx.theme();
        let c = &theme.colors;
        let (fg, bg) = if self.selected {
            (c.accent, c.accent_soft)
        } else {
            (c.text_muted, gpui::transparent_black())
        };
        let hover = c.surface_raised;
        let ring = c.focus_ring;
        let label = self.label.clone();
        div()
            .id(self.id)
            .track_focus(&focus)
            .size(px(32.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(theme.metrics.radius_md))
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(bg)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .focus_visible(move |s| s.border_color(ring))
            .child(Icon::new(self.icon).size(px(17.)).color(fg))
            .tooltip(super::Tooltip::text(label))
            .when_some(self.on_click, |d, f| d.on_click(f))
    }
}
