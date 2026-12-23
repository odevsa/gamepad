//! Every user-visible string of the app (FR-006-04). Add keys with the
//! `add-translation-key` skill; each locale must translate every key.

macro_rules! text_keys {
    ($( $(#[$doc:meta])* $name:ident ),* $(,)?) => {
        /// Identifier of a user-visible string.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum TextKey { $( $(#[$doc])* $name ),* }

        impl TextKey {
            /// Every key, in declaration order.
            pub const ALL: &'static [TextKey] = &[ $( TextKey::$name ),* ];
        }
    };
}

text_keys! {
    // ── App shell ───────────────────────────────────────────────────────────
    /// Product name shown in the sidebar header.
    AppName,
    /// Sidebar section title above the device list.
    Controllers,
    /// Sidebar text when no device is connected.
    NoControllers,
    /// Settings button / page title.
    Settings,
    /// Empty state title (FR-001-08).
    EmptyTitle,
    /// Empty state hint (FR-001-08).
    EmptyHint,
    /// Tab: live tester.
    TabTester,
    /// Tab: diagnostics.
    TabDiagnostics,

    // ── Device header ───────────────────────────────────────────────────────
    /// Layout family: Xbox.
    LayoutXbox,
    /// Layout family: Xbox 360.
    LayoutXbox360,
    /// Layout family: PlayStation.
    LayoutPlayStation,
    /// Layout family: PlayStation 3.
    LayoutPlayStation3,
    /// Layout family: Nintendo.
    LayoutNintendo,
    /// Layout family: single left Joy-Con.
    LayoutJoyConLeft,
    /// Layout family: single right Joy-Con.
    LayoutJoyConRight,
    /// Layout family: generic.
    LayoutGeneric,
    /// Connection: wired (header badge, sidebar tooltip).
    ConnectionWired,
    /// Connection: wireless (header badge, sidebar tooltip).
    ConnectionWireless,
    /// Power: battery percentage, `{percent}`.
    BatteryPercent,
    /// Power: charging, `{percent}`.
    PowerCharging,
    /// Power: fully charged.
    PowerCharged,
    /// Power: unknown.
    PowerUnknown,
    /// Report rate, `{rate}` in Hz.
    ReportRate,
    /// Report rate before any measurement.
    ReportRateUnknown,

    // ── Tester ──────────────────────────────────────────────────────────────
    /// Panel title: sticks.
    Sticks,
    /// Left stick.
    LeftStick,
    /// Right stick.
    RightStick,
    /// Panel title: triggers.
    Triggers,
    /// Left trigger.
    LeftTrigger,
    /// Right trigger.
    RightTrigger,
    /// Card listing the raw axes of an unrecognised device.
    Axes,
    /// Panel title: buttons.
    Buttons,
    /// Panel title: event log.
    Events,
    /// Event log empty state.
    NoEvents,
    /// Event verb: button pressed.
    EventPressed,
    /// Event verb: button released.
    EventReleased,
    /// Event verb: device connected.
    EventConnected,
    /// Event verb: device disconnected.
    EventDisconnected,
    /// D-pad up.
    DpadUp,
    /// D-pad down.
    DpadDown,
    /// D-pad left.
    DpadLeft,
    /// D-pad right.
    DpadRight,

    // ── Rumble ──────────────────────────────────────────────────────────────
    /// Panel title: rumble.
    Rumble,
    /// Strong (low-frequency) motor.
    StrongMotor,
    /// Weak (high-frequency) motor.
    WeakMotor,
    /// Duration label.
    Duration,
    /// Button: play rumble.
    TestRumble,

    // ── Diagnostics ─────────────────────────────────────────────────────────
    /// Deadzone section.
    Deadzone,
    /// Inner deadzone.
    InnerDeadzone,
    /// Outer deadzone (saturation).
    OuterDeadzone,
    /// Raw value label.
    Raw,
    /// Processed value label.
    Processed,
    /// Circularity section.
    Circularity,
    /// Circularity instructions.
    CircularityHint,
    /// Circularity coverage, `{percent}`.
    CircularityCoverage,
    /// Circularity average error, `{percent}`.
    CircularityError,
    /// Drift section.
    Drift,
    /// Drift within deadzone.
    DriftOk,
    /// Drift beyond deadzone.
    DriftDetected,
    /// Drift help text.
    DriftHint,
    /// Button: suggest deadzone from drift.
    Suggest,
    /// Button: reset one control.
    Reset,
    /// Button: reset all diagnostics for the device.
    ResetAll,
    /// Diagnostics intro text.
    DiagnosticsHint,

    // ── Settings ────────────────────────────────────────────────────────────
    /// Settings section: appearance.
    Appearance,
    /// Theme label.
    Theme,
    /// Theme option: follow OS.
    ThemeSystem,
    /// Theme hint for the system option.
    ThemeSystemHint,
    /// Theme: light.
    ThemeLight,
    /// Theme: dark.
    ThemeDark,
    /// Theme: Dracula.
    ThemeDracula,
    /// Theme: Catppuccin.
    ThemeCatppuccin,
    /// Theme: Tokyo Night.
    ThemeTokyoNight,
    /// Theme: One Dark.
    ThemeOneDark,
    /// Theme: Nord.
    ThemeNord,
    /// Theme: Gruvbox.
    ThemeGruvbox,
    /// Theme: Monokai.
    ThemeMonokai,
    /// Theme: Rosé Pine.
    ThemeRosePine,
    /// Theme: Everforest.
    ThemeEverforest,
    /// Theme: Solarized Dark.
    ThemeSolarizedDark,
    /// Theme: Catppuccin Latte.
    ThemeCatppuccinLatte,
    /// Theme: Solarized Light.
    ThemeSolarizedLight,
    /// Settings section/label: language.
    Language,
    /// Language option: follow OS.
    LanguageSystem,
    /// Settings section: keyboard shortcuts.
    Shortcuts,
    /// Shortcut: switch tab.
    ShortcutSwitchTab,
    /// Shortcut: next/previous device.
    ShortcutSwitchDevice,
    /// Shortcut: open settings.
    ShortcutSettings,
    /// Shortcut: close dialog / go back.
    ShortcutClose,
    /// Shortcut: quit.
    ShortcutQuit,
    /// Settings section: about.
    About,
    /// Version line, `{version}`.
    Version,
    /// Where settings are stored.
    SettingsLocation,
    /// Button: close / back.
    Close,
}
