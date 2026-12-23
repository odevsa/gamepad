//! Horizontal level bar (FR-010-03).

use crate::theme::ActiveTheme;
use gpui::{App, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, relative};

/// A thin bar filled to `value` in `0..=1`. Optionally centred (for `-1..=1`).
#[derive(IntoElement)]
pub struct ProgressBar {
    value: f32,
    centered: bool,
    color: Option<Hsla>,
}

impl ProgressBar {
    /// New bar filled to `value` (`0..=1`).
    pub fn new(value: f32) -> Self {
        Self {
            value,
            centered: false,
            color: None,
        }
    }

    /// Bipolar bar for values in `-1..=1`, filled from the centre.
    pub fn centered(value: f32) -> Self {
        Self {
            value,
            centered: true,
            color: None,
        }
    }

    /// Fill colour (defaults to accent).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &cx.theme().colors;
        let fill = self.color.unwrap_or(c.accent);
        let (left, width) = if self.centered {
            let v = self.value.clamp(-1.0, 1.0);
            let half = v.abs() / 2.0;
            (if v < 0.0 { 0.5 - half } else { 0.5 }, half)
        } else {
            (0.0, self.value.clamp(0.0, 1.0))
        };
        div()
            .relative()
            .w_full()
            .h(px(6.))
            .rounded_full()
            .bg(c.surface_raised)
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(left))
                    .w(relative(width))
                    .rounded_full()
                    .bg(fill),
            )
    }
}
