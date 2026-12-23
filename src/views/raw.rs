//! Numbered axes and buttons of an unrecognised device (FR-003-16, FR-003-17).

use super::format;
use crate::app::t;
use gamepad_core::raw::RawControls;
use gamepad_i18n::TextKey;
use gamepad_ui::prelude::*;
use gpui::{App, FontWeight, IntoElement, ParentElement, Styled, div, px};

/// Diameter of a circle in the buttons card.
const CIRCLE: f32 = 40.0;

/// Shown in place of the controller drawing.
pub fn render(controls: &RawControls, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(axes_card(controls, cx))
        .child(buttons_card(controls, cx))
}

fn axes_card(controls: &RawControls, cx: &App) -> impl IntoElement {
    let c = cx.theme().colors;
    let number = |width: f32, text: String| {
        div()
            .w(px(width))
            .flex_none()
            .text_xs()
            .text_right()
            .font_features(tabular_numbers())
            .child(text)
    };
    Card::new()
        .title(t(cx, TextKey::Axes))
        .icon(IconName::Activity)
        .children(controls.axes().iter().enumerate().map(|(i, axis)| {
            let level = format::axis_level(axis.value);
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(number(20., (i + 1).to_string()).text_color(c.text_muted))
                .child(div().flex_1().child(ProgressBar::new(level)))
                .child(number(40., format::percent(level)))
        }))
}

/// A numbered button; lights up when pressed.
pub fn circle(number: usize, pressed: bool, cx: &App) -> gpui::Div {
    let c = cx.theme().colors;
    let (bg, fg, border) = if pressed {
        (c.accent, c.accent_fg, c.accent)
    } else {
        (c.surface_raised, c.text_muted, c.border)
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(26.))
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .font_features(tabular_numbers())
        .child(number.to_string())
}

fn buttons_card(controls: &RawControls, cx: &App) -> impl IntoElement {
    let circles = controls
        .buttons()
        .iter()
        .enumerate()
        .map(|(i, button)| circle(i + 1, button.pressed(), cx).size(px(CIRCLE)));
    Card::new()
        .title(t(cx, TextKey::Buttons))
        .icon(IconName::Gamepad)
        .child(div().flex().flex_wrap().gap_2().children(circles))
}
