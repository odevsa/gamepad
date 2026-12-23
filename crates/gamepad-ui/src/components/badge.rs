//! Status pills (FR-010-03).

use crate::icon::{Icon, IconName};
use crate::theme::ActiveTheme;
use gpui::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px,
};

/// Semantic tone of a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeTone {
    /// Neutral information.
    #[default]
    Neutral,
    /// Accent / active.
    Accent,
    /// Positive.
    Success,
    /// Warning.
    Warning,
    /// Error.
    Danger,
}

/// A compact label with optional icon.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    icon: Option<IconName>,
    tone: BadgeTone,
    mono: bool,
}

impl Badge {
    /// New neutral badge.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            tone: BadgeTone::Neutral,
            mono: false,
        }
    }

    /// Leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Tone.
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Tabular digits (ids, numbers).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let c = &theme.colors;
        let fg = match self.tone {
            BadgeTone::Neutral => c.text_muted,
            BadgeTone::Accent => c.accent,
            BadgeTone::Success => c.success,
            BadgeTone::Warning => c.warning,
            BadgeTone::Danger => c.danger,
        };
        let bg = match self.tone {
            BadgeTone::Neutral => c.surface_raised,
            _ => fg.opacity(0.14),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .h(px(22.))
            .px_2()
            .rounded(px(theme.metrics.radius_sm))
            .bg(bg)
            .text_color(fg)
            .text_xs()
            .whitespace_nowrap()
            .when(self.mono, |d| {
                d.font_features(crate::theme::tabular_numbers())
            })
            .when_some(self.icon, |d, icon| {
                d.child(Icon::new(icon).size(px(13.)).color(fg))
            })
            .child(self.label)
    }
}
