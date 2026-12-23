//! Root layout: sidebar + content (spec 001, 003, 004, 007).

use super::controller::empty_illustration;
use super::{diagnostics, header, settings, sidebar, tester};
use crate::app::actions_impl::*;
use crate::app::{Dispatch, Shell, t};
use gamepad_core::{Action, Tab};
use gamepad_i18n::TextKey;
use gamepad_ui::assets::APP_ICON;
use gamepad_ui::prelude::*;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window, div, img, px,
};

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let c = theme.colors;
        let dispatch = Dispatch::new(&cx.entity());
        let state = &self.state;

        let content = if state.settings_open() {
            settings::render(state, &self.services, &dispatch, window, cx).into_any_element()
        } else if let Some(device) = state.selected() {
            let body = match state.tab() {
                Tab::Tester => {
                    tester::render(state, device, &dispatch, window, cx).into_any_element()
                }
                Tab::Diagnostics => {
                    diagnostics::render(state, device, &dispatch, window, cx).into_any_element()
                }
            };
            div()
                .flex()
                .flex_col()
                .size_full()
                .min_w_0()
                .child(header::render(state, device, &dispatch, cx))
                .child(div().flex_1().min_h_0().child(body))
                .into_any_element()
        } else {
            // FR-001-08, FR-001-12
            EmptyState::new(t(cx, TextKey::EmptyTitle), t(cx, TextKey::EmptyHint))
                .illustration(
                    div()
                        .w(px(360.))
                        .h(px(250.))
                        .child(empty_illustration(&theme)),
                )
                .into_any_element()
        };

        div()
            .id("shell")
            .key_context("Shell")
            .track_focus(&self.focus)
            .on_action(cx.listener(|shell, _: &ToggleSettings, _, cx| {
                let action = if shell.state.settings_open() {
                    Action::CloseSettings
                } else {
                    Action::OpenSettings
                };
                shell.dispatch(action, cx);
            }))
            .on_action(cx.listener(|shell, _: &CloseSettings, _, cx| {
                shell.dispatch(Action::CloseSettings, cx)
            }))
            .on_action(
                cx.listener(|shell, _: &NextDevice, _, cx| shell.dispatch(Action::SelectNext, cx)),
            )
            .on_action(cx.listener(|shell, _: &PreviousDevice, _, cx| {
                shell.dispatch(Action::SelectPrevious, cx)
            }))
            .on_action(cx.listener(|shell, _: &ShowTester, _, cx| {
                shell.dispatch(Action::SetTab(Tab::Tester), cx)
            }))
            .on_action(cx.listener(|shell, _: &ShowDiagnostics, _, cx| {
                shell.dispatch(Action::SetTab(Tab::Diagnostics), cx)
            }))
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .size_full()
            .font(gamepad_ui::font::ui_font(cx))
            .text_color(c.text)
            .text_sm()
            .child(
                // Spec 012: the app draws its own title bar.
                WindowFrame::new()
                    .child(
                        TitleBar::new(t(cx, TextKey::AppName), t(cx, TextKey::Close))
                            .icon(img(APP_ICON).size(px(26.)).flex_none()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .child(sidebar::render(state, &dispatch, window, cx))
                            .child(div().flex_1().min_w_0().h_full().child(content)),
                    ),
            )
    }
}
