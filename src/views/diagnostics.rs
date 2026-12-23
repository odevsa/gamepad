//! Diagnostics tab: deadzones, circularity, drift (spec 004).

use super::controller::plot::{PlotData, stick_plot};
use super::format;
use crate::app::{Dispatch, t, translator};
use gamepad_core::diagnostics::{CircularityResult, Deadzone, DriftStatus, drift_status};
use gamepad_core::settings::DeadzoneControl;
use gamepad_core::state::Device;
use gamepad_core::{Action, AppState, Side};
use gamepad_i18n::TextKey;
use gamepad_ui::prelude::*;
use gpui::{
    AnyElement, App, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

pub fn render(
    state: &AppState,
    device: &Device,
    dispatch: &Dispatch,
    window: &mut Window,
    cx: &App,
) -> impl IntoElement {
    let c = cx.theme().colors;
    let narrow = f32::from(window.viewport_size().width) < 1100.0;
    let grid = |cards: Vec<AnyElement>| {
        let cell = |card| {
            div()
                .min_w_0()
                .map(|d| if narrow { d.w_full() } else { d.flex_1() })
                .child(card)
        };
        div()
            .flex()
            .gap_4()
            .when(narrow, |d| d.flex_col())
            .children(cards.into_iter().map(cell))
    };
    // FR-003-19: a single Joy-Con has one stick and one trigger; they share a row.
    let sides = Side::ALL
        .into_iter()
        .filter(|side| device.info.layout.has_side(*side));
    let sticks = sides
        .clone()
        .map(|side| stick_card(state, device, side, dispatch, cx).into_any_element());
    let triggers =
        sides.map(|side| trigger_card(state, device, side, dispatch, cx).into_any_element());
    let rows: Vec<Vec<AnyElement>> = if device.info.layout.single_side().is_some() {
        vec![sticks.chain(triggers).collect()]
    } else {
        vec![sticks.collect(), triggers.collect()]
    };
    let intro = div()
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(c.text_muted)
                .child(t(cx, TextKey::DiagnosticsHint)),
        )
        .child(
            Button::new("reset-all", t(cx, TextKey::ResetAll))
                .icon(IconName::Reset)
                .variant(ButtonVariant::Danger)
                .on_click(dispatch.on_click(Action::ResetDevice)),
        );
    div()
        .id("diagnostics")
        .size_full()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .p_6()
                .child(intro)
                .children(rows.into_iter().map(grid)),
        )
}

fn side_id(prefix: &'static str, side: Side) -> (&'static str, usize) {
    (prefix, side.index())
}

fn deadzone_sliders(
    control: DeadzoneControl,
    dz: Deadzone,
    dispatch: &Dispatch,
    cx: &App,
) -> impl IntoElement {
    let c = cx.theme().colors;
    let (side, prefix) = match control {
        DeadzoneControl::Stick(s) => (s, ("stick-inner", "stick-outer", "reset-stick")),
        DeadzoneControl::Trigger(s) => (s, ("trigger-inner", "trigger-outer", "reset-trigger")),
    };
    let row = |label: &'static str, value: f32, slider: Slider| {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(px(96.))
                    .flex_none()
                    .text_xs()
                    .text_color(c.text_muted)
                    .child(label),
            )
            .child(div().flex_1().child(slider))
            .child(
                div()
                    .w(px(44.))
                    .text_xs()
                    .text_right()
                    .font_features(tabular_numbers())
                    .child(format!("{value:.2}")),
            )
    };
    let d1 = dispatch.clone();
    let d2 = dispatch.clone();
    let (lo, hi) = Deadzone::INNER_RANGE;
    let (olo, ohi) = Deadzone::OUTER_RANGE;
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            // FR-004-11: the reset sits with the sliders it restores.
            SectionHeader::new(t(cx, TextKey::Deadzone)).action(
                Button::new(side_id(prefix.2, side), t(cx, TextKey::Reset))
                    .icon(IconName::Reset)
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_click(dispatch.on_click(Action::ResetDeadzone(control))),
            ),
        )
        .child(row(
            t(cx, TextKey::InnerDeadzone),
            dz.inner,
            Slider::new(side_id(prefix.0, side), dz.inner, lo, hi).on_change(move |v, _, cx| {
                d1.send(
                    Action::SetDeadzone(control, Deadzone { inner: v, ..dz }),
                    cx,
                )
            }),
        ))
        .child(row(
            t(cx, TextKey::OuterDeadzone),
            dz.outer,
            Slider::new(side_id(prefix.1, side), dz.outer, olo, ohi).on_change(move |v, _, cx| {
                d2.send(
                    Action::SetDeadzone(control, Deadzone { outer: v, ..dz }),
                    cx,
                )
            }),
        ))
}

/// A labelled value: one number per line, so it fits narrow columns.
fn readout(label: &'static str, values: Vec<String>, color: Hsla, cx: &App) -> gpui::Div {
    let c = cx.theme().colors;
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_xs().text_color(c.text_subtle).child(label))
        .children(values.into_iter().map(|value| {
            div()
                .text_sm()
                .font_features(tabular_numbers())
                .text_color(color)
                .child(value)
        }))
}

fn stick_card(
    state: &AppState,
    device: &Device,
    side: Side,
    dispatch: &Dispatch,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let c = theme.colors;
    let i18n = translator(cx);
    let control = DeadzoneControl::Stick(side);
    let dz = state.device_settings(device).get(control);
    let raw = device.input.stick(side);
    let processed = state.processed_stick(device, side);
    let tracker = &device.circularity[side.index()];
    let title = t(
        cx,
        if side == Side::Left {
            TextKey::LeftStick
        } else {
            TextKey::RightStick
        },
    );

    let circularity = match tracker.result() {
        CircularityResult::Collecting { coverage } => Badge::new(i18n.fmt(
            TextKey::CircularityCoverage,
            &[("percent", &format!("{coverage:.0}"))],
        ))
        .mono(),
        CircularityResult::Ready { error } => {
            let tone = if error < 8.0 {
                BadgeTone::Success
            } else {
                BadgeTone::Warning
            };
            Badge::new(i18n.fmt(
                TextKey::CircularityError,
                &[("percent", &format!("{error:.1}"))],
            ))
            .tone(tone)
            .mono()
        }
    };
    let (drift_key, drift_tone) = match drift_status(raw, dz) {
        DriftStatus::Ok => (TextKey::DriftOk, BadgeTone::Success),
        DriftStatus::Drift => (TextKey::DriftDetected, BadgeTone::Warning),
    };

    let hint = |key| div().text_xs().text_color(c.text_muted).child(t(cx, key));
    let section = || div().flex().flex_col().gap_2();

    // FR-004-12: only the plot and the short numbers share a row; everything with
    // translated text gets the full card width.
    Card::new()
        .title(title)
        .icon(IconName::Target)
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(div().size(px(180.)).flex_none().child(stick_plot(
                    PlotData {
                        raw,
                        processed,
                        deadzone: dz,
                        radii: *tracker.radii(),
                    },
                    &theme,
                )))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .flex_1()
                        .min_w_0()
                        .child(readout(
                            t(cx, TextKey::Raw),
                            vec![format::axis(raw.x), format::axis(raw.y)],
                            c.text,
                            cx,
                        ))
                        .child(readout(
                            t(cx, TextKey::Processed),
                            vec![format::axis(processed.x), format::axis(processed.y)],
                            c.accent,
                            cx,
                        )),
                ),
        )
        .child(Divider)
        .child(
            section()
                .child(
                    SectionHeader::new(t(cx, TextKey::Circularity))
                        .action(circularity)
                        .action(
                            Button::new(side_id("reset-circ", side), t(cx, TextKey::Reset))
                                .icon(IconName::Reset)
                                .size(ButtonSize::Small)
                                .variant(ButtonVariant::Ghost)
                                .on_click(dispatch.on_click(Action::ResetCircularity(side))),
                        ),
                )
                .child(hint(TextKey::CircularityHint)),
        )
        .child(Divider)
        .child(
            section()
                .child(SectionHeader::new(t(cx, TextKey::Drift)))
                .child(hint(TextKey::DriftHint))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(Badge::new(format!("{:.3}", raw.length())).mono())
                        .child(Badge::new(t(cx, drift_key)).tone(drift_tone))
                        .child(
                            Button::new(side_id("suggest", side), t(cx, TextKey::Suggest))
                                .icon(IconName::Sparkles)
                                .size(ButtonSize::Small)
                                .on_click(dispatch.on_click(Action::SuggestDeadzone(side))),
                        ),
                ),
        )
        .child(Divider)
        .child(deadzone_sliders(control, dz, dispatch, cx))
}

fn trigger_card(
    state: &AppState,
    device: &Device,
    side: Side,
    dispatch: &Dispatch,
    cx: &App,
) -> impl IntoElement {
    let control = DeadzoneControl::Trigger(side);
    let dz = state.device_settings(device).get(control);
    let raw = device.input.trigger(side);
    let processed = state.processed_trigger(device, side);
    let title = t(
        cx,
        if side == Side::Left {
            TextKey::LeftTrigger
        } else {
            TextKey::RightTrigger
        },
    );
    let c = cx.theme().colors;
    Card::new()
        .title(title)
        .icon(IconName::Activity)
        .child(
            div()
                .flex()
                .gap_3()
                .child(
                    readout(t(cx, TextKey::Raw), vec![format::percent(raw)], c.text, cx).flex_1(),
                )
                .child(
                    readout(
                        t(cx, TextKey::Processed),
                        vec![format::percent(processed)],
                        c.accent,
                        cx,
                    )
                    .flex_1(),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(ProgressBar::new(raw).color(c.text_subtle))
                .child(ProgressBar::new(processed)),
        )
        .child(Divider)
        .child(deadzone_sliders(control, dz, dispatch, cx))
}
