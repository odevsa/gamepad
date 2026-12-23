//! Device list + settings entry (spec 001).

use super::format;
use crate::app::{Dispatch, t, translator};
use gamepad_core::{Action, AppState};
use gamepad_i18n::TextKey;
use gamepad_ui::prelude::*;
use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};

pub fn render(
    state: &AppState,
    dispatch: &Dispatch,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let c = theme.colors;
    let i18n = translator(cx);

    let mut list = div()
        .id("devices")
        .flex()
        .flex_col()
        .gap_1()
        .px_3()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll();
    if state.devices().is_empty() {
        list = list.child(
            div()
                .px_3()
                .py_2()
                .text_xs()
                .text_color(c.text_subtle)
                .child(t(cx, TextKey::NoControllers)),
        );
    }
    for device in state.devices() {
        let subtitle = match device.info.vid_pid() {
            Some(ids) => format!("{} · {ids}", i18n.t(format::layout_key(device.info.layout))),
            None => i18n.t(format::layout_key(device.info.layout)).to_owned(),
        };
        let selected = state.selected_id() == Some(device.id) && !state.settings_open();
        list = list.child(
            ListItem::new(("device", device.id.0 as usize), device.info.name.clone())
                .icon(IconName::Gamepad)
                .icon_size(px(28.))
                .subtitle(subtitle)
                .selected(selected)
                .trailing(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_2()
                        .when_some(device.info.connection(), |d, connection| {
                            let (icon, key) = format::connection(connection);
                            d.child(
                                div()
                                    .id(("connection", device.id.0 as usize))
                                    .tooltip(Tooltip::text(t(cx, key)))
                                    .child(Icon::new(icon)),
                            )
                        })
                        .child(div().size(px(8.)).rounded_full().bg(c.success)),
                )
                .on_click(dispatch.on_click(Action::SelectDevice(device.id))),
        );
    }

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(theme.metrics.sidebar_width))
        .h_full()
        .bg(c.surface)
        .rounded_bl(window_corners(window, cx).bottom_left)
        .border_r_1()
        .border_color(c.border)
        .child(
            div()
                .px_4()
                .pt_4()
                .pb_2()
                .child(SectionHeader::new(t(cx, TextKey::Controllers))),
        )
        .child(list)
        .child(Divider)
        .child(
            div().p_3().child(
                ListItem::new("open-settings", t(cx, TextKey::Settings))
                    .icon(IconName::Settings)
                    .trailing(Kbd::new("Ctrl ,"))
                    .selected(state.settings_open())
                    .on_click(dispatch.on_click(if state.settings_open() {
                        Action::CloseSettings
                    } else {
                        Action::OpenSettings
                    })),
            ),
        )
}
