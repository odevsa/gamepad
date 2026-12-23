//! Settings view: appearance, language, shortcuts, about (spec 005, 006, 007).

use crate::app::{Dispatch, Services, actions_impl::SHORTCUTS, t, translator};
use gamepad_core::{Action, AppState};
use gamepad_i18n::{Language, LanguagePreference, TextKey};
use gamepad_theme::{ThemeId, ThemePreference};
use gamepad_ui::prelude::*;
use gamepad_ui::theme::to_hsla;
use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

fn theme_key(pref: ThemePreference) -> TextKey {
    match pref {
        ThemePreference::System => TextKey::ThemeSystem,
        ThemePreference::Fixed(ThemeId::Light) => TextKey::ThemeLight,
        ThemePreference::Fixed(ThemeId::Dark) => TextKey::ThemeDark,
        ThemePreference::Fixed(ThemeId::Dracula) => TextKey::ThemeDracula,
        ThemePreference::Fixed(ThemeId::Catppuccin) => TextKey::ThemeCatppuccin,
        ThemePreference::Fixed(ThemeId::TokyoNight) => TextKey::ThemeTokyoNight,
        ThemePreference::Fixed(ThemeId::OneDark) => TextKey::ThemeOneDark,
        ThemePreference::Fixed(ThemeId::Nord) => TextKey::ThemeNord,
        ThemePreference::Fixed(ThemeId::Gruvbox) => TextKey::ThemeGruvbox,
        ThemePreference::Fixed(ThemeId::Monokai) => TextKey::ThemeMonokai,
        ThemePreference::Fixed(ThemeId::RosePine) => TextKey::ThemeRosePine,
        ThemePreference::Fixed(ThemeId::Everforest) => TextKey::ThemeEverforest,
        ThemePreference::Fixed(ThemeId::SolarizedDark) => TextKey::ThemeSolarizedDark,
        ThemePreference::Fixed(ThemeId::CatppuccinLatte) => TextKey::ThemeCatppuccinLatte,
        ThemePreference::Fixed(ThemeId::SolarizedLight) => TextKey::ThemeSolarizedLight,
    }
}

/// A theme choice card with a miniature preview of its palette.
fn theme_card(
    pref: ThemePreference,
    selected: bool,
    dispatch: &Dispatch,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let c = theme.colors;
    // gpui clips to rectangles, so the preview rounds the card corners it touches:
    // the card radius minus its 2 px border.
    let corner = px(theme.metrics.radius_lg - 2.0);
    let preview = |id: ThemeId, left: bool, right: bool| {
        let p = id.palette();
        div()
            .when(left, |d| d.rounded_tl(corner))
            .when(right, |d| d.rounded_tr(corner))
            .flex()
            .flex_1()
            .h_full()
            .p(px(6.))
            .gap(px(4.))
            .bg(to_hsla(p.background))
            .child(
                div()
                    .w(px(14.))
                    .h_full()
                    .rounded(px(3.))
                    .bg(to_hsla(p.surface)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(4.))
                    .child(
                        div()
                            .h(px(8.))
                            .w_full()
                            .rounded(px(3.))
                            .bg(to_hsla(p.surface_raised)),
                    )
                    .child(
                        div()
                            .h(px(8.))
                            .w(px(28.))
                            .rounded(px(3.))
                            .bg(to_hsla(p.accent)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(3.))
                            .child(div().size(px(7.)).rounded_full().bg(to_hsla(p.face_green)))
                            .child(div().size(px(7.)).rounded_full().bg(to_hsla(p.face_red)))
                            .child(div().size(px(7.)).rounded_full().bg(to_hsla(p.face_blue)))
                            .child(div().size(px(7.)).rounded_full().bg(to_hsla(p.face_yellow))),
                    ),
            )
    };
    let swatch = match pref {
        ThemePreference::System => div()
            .flex()
            .size_full()
            .child(preview(ThemeId::Light, true, false))
            .child(preview(ThemeId::Dark, false, true)),
        ThemePreference::Fixed(id) => div().flex().size_full().child(preview(id, true, true)),
    };
    let icon = match pref {
        _ if selected => IconName::Check,
        ThemePreference::System => IconName::Monitor,
        ThemePreference::Fixed(id) if id.is_dark() => IconName::Moon,
        ThemePreference::Fixed(_) => IconName::Sun,
    };
    let id: ElementId = ("theme", pref_index(pref)).into();
    let ring = c.focus_ring;
    let hover = c.border_strong;
    div()
        .id(id)
        .flex()
        .flex_col()
        .w(px(175.)) // four per row at the full settings width
        .flex_none()
        .rounded(px(theme.metrics.radius_lg))
        .border_2()
        .border_color(if selected { c.accent } else { c.border })
        .bg(c.surface)
        .overflow_hidden()
        .cursor_pointer()
        .when(!selected, |d| d.hover(move |s| s.border_color(hover)))
        .focus_visible(move |s| s.border_color(ring))
        .child(
            div()
                .h(px(72.))
                .border_b_1()
                .border_color(c.border)
                .child(swatch),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .child(Icon::new(icon).size(px(14.)).color(if selected {
                    c.accent
                } else {
                    c.text_muted
                }))
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(t(cx, theme_key(pref))),
                ),
        )
        .on_click(dispatch.on_click(Action::SetTheme(pref)))
}

fn pref_index(pref: ThemePreference) -> usize {
    match pref {
        ThemePreference::System => 0,
        ThemePreference::Fixed(id) => 1 + ThemeId::ALL.iter().position(|t| *t == id).unwrap_or(0),
    }
}

pub fn render(
    state: &AppState,
    services: &Services,
    dispatch: &Dispatch,
    _window: &mut Window,
    cx: &App,
) -> impl IntoElement {
    let c = cx.theme().colors;
    let i18n = translator(cx);
    let settings = state.settings();

    let mut themes = div().flex().flex_wrap().gap_3();
    let prefs =
        std::iter::once(ThemePreference::System).chain(ThemeId::ALL.map(ThemePreference::Fixed));
    for pref in prefs {
        themes = themes.child(theme_card(pref, settings.theme == pref, dispatch, cx));
    }

    // FR-006-11: languages in their own name; "System" shows what it resolves to.
    let detected = LanguagePreference::System.resolve(services.os_locale.as_deref());
    let mut options = vec![SelectOption::new(format!(
        "{} ({})",
        t(cx, TextKey::LanguageSystem),
        detected.native_name()
    ))];
    options.extend(
        Language::ALL
            .iter()
            .map(|l| SelectOption::new(l.native_name())),
    );
    let selected = match settings.language {
        LanguagePreference::System => 0,
        LanguagePreference::Fixed(l) => 1 + Language::ALL.iter().position(|x| *x == l).unwrap_or(0),
    };
    let d = dispatch.clone();
    let language = Select::new("language", options, selected)
        .icon(IconName::Globe)
        .on_select(move |i, _, cx| {
            let pref = if i == 0 {
                LanguagePreference::System
            } else {
                LanguagePreference::Fixed(Language::ALL[(i - 1).min(Language::ALL.len() - 1)])
            };
            d.send(Action::SetLanguage(pref), cx);
        });

    let mut shortcuts = div().flex().flex_col().gap_2();
    for (keys, key) in SHORTCUTS {
        shortcuts = shortcuts.child(
            div()
                .flex()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .text_color(c.text_muted)
                        .child(t(cx, *key)),
                )
                .child(Kbd::new(*keys)),
        );
    }

    let version = i18n.fmt(TextKey::Version, &[("version", env!("CARGO_PKG_VERSION"))]);
    let location = services.settings.location().unwrap_or_default();

    div().id("settings").size_full().overflow_y_scroll().child(
        div()
            .max_w(px(820.))
            .mx_auto()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t(cx, TextKey::Settings)),
                    )
                    .child(
                        Button::new("close-settings", t(cx, TextKey::Close))
                            .icon(IconName::Close)
                            .variant(ButtonVariant::Ghost)
                            .on_click(dispatch.on_click(Action::CloseSettings)),
                    ),
            )
            .child(
                Card::new()
                    .title(t(cx, TextKey::Appearance))
                    .icon(IconName::Palette)
                    .child(
                        div()
                            .text_xs()
                            .text_color(c.text_muted)
                            .child(t(cx, TextKey::ThemeSystemHint)),
                    )
                    .child(themes),
            )
            .child(
                Card::new()
                    .title(t(cx, TextKey::Language))
                    .icon(IconName::Globe)
                    .child(language),
            )
            .child(
                Card::new()
                    .title(t(cx, TextKey::Shortcuts))
                    .icon(IconName::Keyboard)
                    .child(shortcuts),
            )
            .child(
                Card::new()
                    .title(t(cx, TextKey::About))
                    .icon(IconName::Info)
                    .child(div().text_sm().child(version))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(SectionHeader::new(t(cx, TextKey::SettingsLocation)))
                            .child(div().text_xs().text_color(c.text_muted).child(location)),
                    ),
            ),
    )
}
