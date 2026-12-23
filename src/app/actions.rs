//! Keyboard actions and bindings (FR-001-06, FR-007-06, NFR-UX-01).

use gpui::{App, KeyBinding, actions};

actions!(
    gamepad,
    [
        Quit,
        ToggleSettings,
        CloseSettings,
        NextDevice,
        PreviousDevice,
        ShowTester,
        ShowDiagnostics,
        FocusNext,
        FocusPrevious
    ]
);

/// Shortcut table shown in Settings: (keys, description key).
pub const SHORTCUTS: &[(&str, gamepad_i18n::TextKey)] = &[
    ("Ctrl 1 / 2", gamepad_i18n::TextKey::ShortcutSwitchTab),
    ("Ctrl [ / ]", gamepad_i18n::TextKey::ShortcutSwitchDevice),
    ("Ctrl ,", gamepad_i18n::TextKey::ShortcutSettings),
    ("Esc", gamepad_i18n::TextKey::ShortcutClose),
    ("Ctrl Q", gamepad_i18n::TextKey::ShortcutQuit),
];

/// Installs global key bindings.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("ctrl-,", ToggleSettings, None),
        KeyBinding::new("cmd-,", ToggleSettings, None),
        KeyBinding::new("escape", CloseSettings, None),
        KeyBinding::new("ctrl-]", NextDevice, None),
        KeyBinding::new("ctrl-[", PreviousDevice, None),
        KeyBinding::new("ctrl-1", ShowTester, None),
        KeyBinding::new("ctrl-2", ShowDiagnostics, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
}

/// Registers app-level action handlers.
pub fn register_actions(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
}
