//! gpui bridge for the active translator (spec 006).

use gamepad_i18n::{I18n, TextKey};
use gpui::{App, Global};

/// The active translator, derived from settings + OS locale by the shell.
#[derive(Debug, Clone, Copy, Default)]
pub struct Locale(pub I18n);

impl Global for Locale {}

/// Translation of `key` in the active language.
pub fn t(cx: &App, key: TextKey) -> &'static str {
    cx.try_global::<Locale>()
        .copied()
        .unwrap_or_default()
        .0
        .t(key)
}

/// Active translator (for `fmt`).
pub fn translator(cx: &App) -> I18n {
    cx.try_global::<Locale>().copied().unwrap_or_default().0
}
