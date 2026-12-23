//! Device header: name, badges and tabs (FR-001-07, FR-002-11).

use super::format;
use crate::app::{Dispatch, t, translator};
use gamepad_core::state::Device;
use gamepad_core::{Action, AppState, Tab};
use gamepad_i18n::TextKey;
use gamepad_ui::prelude::*;
use gpui::{App, FontWeight, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};

pub fn render(
    state: &AppState,
    device: &Device,
    dispatch: &Dispatch,
    cx: &App,
) -> impl IntoElement {
    let c = cx.theme().colors;
    let i18n = translator(cx);
    let rate = match device.rate.rate() {
        Some(hz) => Badge::new(i18n.fmt(TextKey::ReportRate, &[("rate", &hz.to_string())]))
            .icon(IconName::Activity)
            .tone(BadgeTone::Accent)
            .mono(),
        None => Badge::new(t(cx, TextKey::ReportRateUnknown)).icon(IconName::Activity),
    };
    let selected_tab = Tab::ALL.iter().position(|t| *t == state.tab()).unwrap_or(0);
    let d = dispatch.clone();

    div()
        .flex()
        .items_center()
        .gap_4()
        .px_6()
        .py_4()
        .border_b_1()
        .border_color(c.border)
        .bg(c.surface)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(device.info.name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            Badge::new(format::layout_name(device.info.layout, i18n))
                                .icon(IconName::Gamepad),
                        )
                        .when_some(device.info.vid_pid(), |d, ids| {
                            d.child(Badge::new(ids).icon(IconName::Usb).mono())
                        })
                        .children(
                            format::status(&device.info, i18n)
                                .into_iter()
                                .map(|(icon, text)| Badge::new(text).icon(icon)),
                        )
                        .child(rate),
                ),
        )
        .child(
            SegmentedControl::new(
                "tabs",
                vec![
                    Segment::new(t(cx, TextKey::TabTester)).icon(IconName::Gamepad),
                    Segment::new(t(cx, TextKey::TabDiagnostics)).icon(IconName::Target),
                ],
                selected_tab,
            )
            .on_select(move |index, _, cx| d.send(Action::SetTab(Tab::ALL[index.min(1)]), cx)),
        )
        .child(div().w(px(0.)))
}
