//! Tester tab: live drawing + values, buttons, rumble and event log (spec 003, 009).

use super::controller::{Snapshot, controller};
use super::format::{self, ChipLabel};
use super::raw;
use crate::app::{Dispatch, t, translator};
use gamepad_core::event_log::LogKind;
use gamepad_core::layout::LayoutKind;
use gamepad_core::state::{Device, RumbleConfig};
use gamepad_core::{Action, AppState, Button, Side};
use gamepad_i18n::{I18n, TextKey};
use gamepad_ui::components::Button as UiButton;
use gamepad_ui::prelude::*;
use gpui::{
    AnyElement, App, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

/// Window width below which the side panel moves under the drawing (docs/conventions/ui.md).
const STACK_BELOW: f32 = 1000.0;
/// Width of the scrolling side panel, including its padding.
const PANEL_WIDTH: f32 = 380.0;
/// Width of row labels; fits the longest translation.
const LABEL_WIDTH: f32 = 116.0;
/// Number of log rows shown.
const LOG_ROWS: usize = 14;

pub fn render(
    state: &AppState,
    device: &Device,
    dispatch: &Dispatch,
    window: &mut Window,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let stacked = f32::from(window.viewport_size().width) < STACK_BELOW;
    let drawing = || {
        Card::new()
            .grow()
            .child(div().flex_1().min_h(px(260.)).child(controller(
                Snapshot::capture(device.info.layout, &device.input),
                &theme,
            )))
    };

    let panel = div()
        .flex()
        .flex_col()
        .gap_4()
        // FR-003-16: logical names mean nothing on an unrecognised device.
        .when(device.raw.is_none(), |d| {
            d.child(sticks_card(device, cx))
                .child(buttons_card(device, cx))
        })
        // FR-009-07: no card at all without force feedback.
        .when(device.info.ff_supported, |d| {
            d.child(rumble_card(state, dispatch, cx))
        })
        .child(events_card(state, device, cx));

    // FR-003-13: the scrolling element is never the flex column itself. Its cards
    // would shrink to the window height (and be clipped) instead of overflowing.
    if stacked {
        let main = match &device.raw {
            Some(controls) => raw::render(controls, cx).into_any_element(),
            None => div()
                .flex()
                .flex_col()
                .flex_none()
                .h(px(380.))
                .child(drawing())
                .into_any_element(),
        };
        return div()
            .id("tester")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .child(main)
                    .child(panel),
            )
            .into_any_element();
    }
    let main = match &device.raw {
        Some(controls) => div()
            .id("raw-controls")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .child(div().py_6().pl_6().child(raw::render(controls, cx)))
            .into_any_element(),
        None => div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .py_6()
            .pl_6()
            .child(drawing())
            .into_any_element(),
    };
    div()
        .size_full()
        .flex()
        .child(main)
        .child(
            div()
                .id("tester-panel")
                .flex_none()
                .w(px(PANEL_WIDTH))
                .h_full()
                .overflow_y_scroll()
                .child(panel.py_6().pl_4().pr_6()),
        )
        .into_any_element()
}

fn value_row(
    label: &'static str,
    value: String,
    bar: impl IntoElement,
    cx: &App,
) -> impl IntoElement {
    let c = cx.theme().colors;
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .w(px(LABEL_WIDTH))
                .flex_none()
                .text_xs()
                .text_color(c.text_muted)
                .truncate()
                .child(label),
        )
        .child(div().flex_1().child(bar))
        .child(
            div()
                .w(px(56.))
                .flex_none()
                .text_xs()
                .text_right()
                .font_features(tabular_numbers())
                .child(value),
        )
}

fn sticks_card(device: &Device, cx: &App) -> impl IntoElement {
    let input = &device.input;
    let has_side = |side| device.info.layout.has_side(side); // FR-003-19
    let mut card = Card::new()
        .title(t(cx, TextKey::Sticks))
        .icon(IconName::Target);
    for (side, key) in [
        (Side::Left, TextKey::LeftStick),
        (Side::Right, TextKey::RightStick),
    ]
    .into_iter()
    .filter(|(side, _)| has_side(*side))
    {
        let v = input.stick(side);
        card = card
            .child(value_row(
                t(cx, key),
                format::axis(v.x),
                ProgressBar::centered(v.x),
                cx,
            ))
            .child(value_row(
                "",
                format::axis(v.y),
                ProgressBar::centered(v.y),
                cx,
            ));
    }
    card = card.child(Divider);
    for (side, key) in [
        (Side::Left, TextKey::LeftTrigger),
        (Side::Right, TextKey::RightTrigger),
    ]
    .into_iter()
    .filter(|(side, _)| has_side(*side))
    {
        let v = input.trigger(side);
        card = card.child(value_row(
            t(cx, key),
            format::percent(v),
            ProgressBar::new(v),
            cx,
        ));
    }
    card
}

/// A small label chip for a button; lights up when pressed (FR-003-09).
pub fn chip(layout: LayoutKind, button: Button, pressed: bool, i18n: I18n, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let c = theme.colors;
    let (bg, fg, border): (Hsla, Hsla, Hsla) = if pressed {
        (c.accent, c.accent_fg, c.accent)
    } else {
        (c.surface_raised, c.text_muted, c.border)
    };
    let base = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(26.))
        .min_w(px(34.))
        .px_2()
        .rounded(px(theme.metrics.radius_sm))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD);
    match format::chip_label(layout, button, i18n) {
        ChipLabel::Text(text) => base.child(text).into_any_element(),
        ChipLabel::Icon(icon, _) => base
            .child(Icon::new(icon).size(px(13.)).color(fg))
            .into_any_element(),
    }
}

fn buttons_card(device: &Device, cx: &App) -> impl IntoElement {
    let i18n = translator(cx);
    let mut grid = div().flex().flex_wrap().gap(px(6.));
    let layout = device.info.layout;
    for &b in Button::ALL.iter().filter(|b| layout.has_button(**b)) {
        grid = grid.child(chip(layout, b, device.input.pressed(b), i18n, cx));
    }
    Card::new()
        .title(t(cx, TextKey::Buttons))
        .icon(IconName::Gamepad)
        .child(grid)
}

fn rumble_card(state: &AppState, dispatch: &Dispatch, cx: &App) -> impl IntoElement {
    let c = cx.theme().colors;
    let card = Card::new()
        .title(t(cx, TextKey::Rumble))
        .icon(IconName::Vibrate);
    let config = state.rumble();
    let slider_row =
        |id: &'static str, key: TextKey, value: f32, set: fn(RumbleConfig, f32) -> RumbleConfig| {
            let d = dispatch.clone();
            value_row(
                t(cx, key),
                format::percent(value),
                Slider::new(id, value, 0.0, 1.0)
                    .step(0.05)
                    .on_change(move |v, _, cx| {
                        d.send(Action::SetRumble(set(config, v)), cx);
                    }),
                cx,
            )
        };
    let durations: Vec<Segment> = RumbleConfig::DURATIONS_MS
        .iter()
        .map(|ms| {
            Segment::new(if *ms < 1000 {
                format!("{ms} ms")
            } else {
                format!("{} s", ms / 1000)
            })
        })
        .collect();
    let selected = RumbleConfig::DURATIONS_MS
        .iter()
        .position(|d| *d == config.duration_ms)
        .unwrap_or(1);
    let d = dispatch.clone();
    card.child(slider_row(
        "rumble-strong",
        TextKey::StrongMotor,
        config.strong,
        |c, v| RumbleConfig { strong: v, ..c },
    ))
    .child(slider_row(
        "rumble-weak",
        TextKey::WeakMotor,
        config.weak,
        |c, v| RumbleConfig { weak: v, ..c },
    ))
    .child(
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(px(LABEL_WIDTH))
                    .flex_none()
                    .text_xs()
                    .text_color(c.text_muted)
                    .child(t(cx, TextKey::Duration)),
            )
            .child(
                SegmentedControl::new("rumble-duration", durations, selected).on_select(
                    move |i, _, cx| {
                        let ms =
                            RumbleConfig::DURATIONS_MS[i.min(RumbleConfig::DURATIONS_MS.len() - 1)];
                        d.send(
                            Action::SetRumble(RumbleConfig {
                                duration_ms: ms,
                                ..config
                            }),
                            cx,
                        );
                    },
                ),
            ),
    )
    .child(
        UiButton::new("rumble-test", t(cx, TextKey::TestRumble))
            .icon(IconName::Vibrate)
            .variant(ButtonVariant::Primary)
            .full_width()
            .on_click(dispatch.on_click(Action::TestRumble)),
    )
}

fn events_card(state: &AppState, device: &Device, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let c = theme.colors;
    let i18n = translator(cx);
    let entries: Vec<_> = state
        .log()
        .for_device(device.id)
        .take(LOG_ROWS + 1)
        .collect();
    let mut list = div().flex().flex_col().gap_1();
    if entries.is_empty() {
        list = list.child(
            div()
                .text_xs()
                .text_color(c.text_subtle)
                .child(t(cx, TextKey::NoEvents)),
        );
    }
    for (i, entry) in entries.iter().take(LOG_ROWS).enumerate() {
        let (lead, verb, tone): (AnyElement, TextKey, Hsla) = match &entry.kind {
            LogKind::Pressed(b) => (
                chip(device.info.layout, *b, true, i18n, cx),
                TextKey::EventPressed,
                c.text,
            ),
            LogKind::Released(b) => (
                chip(device.info.layout, *b, false, i18n, cx),
                TextKey::EventReleased,
                c.text_muted,
            ),
            LogKind::RawPressed(number) => (
                raw::circle(*number, true, cx).into_any_element(),
                TextKey::EventPressed,
                c.text,
            ),
            LogKind::RawReleased(number) => (
                raw::circle(*number, false, cx).into_any_element(),
                TextKey::EventReleased,
                c.text_muted,
            ),
            LogKind::Connected(_) => (
                Icon::new(IconName::Plug)
                    .color(c.success)
                    .into_any_element(),
                TextKey::EventConnected,
                c.success,
            ),
            LogKind::Disconnected(_) => (
                Icon::new(IconName::Close)
                    .color(c.danger)
                    .into_any_element(),
                TextKey::EventDisconnected,
                c.danger,
            ),
        };
        let delta = entries
            .get(i + 1)
            .map(|older| format::delta(entry.at, older.at))
            .unwrap_or_default();
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .h(px(30.))
                .child(div().w(px(44.)).flex().child(lead))
                .child(div().flex_1().text_xs().text_color(tone).child(t(cx, verb)))
                .child(
                    div()
                        .text_xs()
                        .text_color(c.text_subtle)
                        .font_features(tabular_numbers())
                        .child(delta),
                ),
        );
    }
    Card::new()
        .title(t(cx, TextKey::Events))
        .icon(IconName::List)
        .child(list)
}
