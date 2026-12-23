//! French.
use crate::TextKey::{self, *};

pub(crate) fn translate(key: TextKey) -> &'static str {
    match key {
        AppName => "Gamepad",
        Controllers => "Manettes",
        NoControllers => "Aucune manette pour l’instant",
        Settings => "Paramètres",
        EmptyTitle => "Connectez une manette",
        EmptyHint => {
            "Branchez une manette en USB ou associez-la en Bluetooth. Elle apparaîtra ici automatiquement."
        }
        TabTester => "Testeur",
        TabDiagnostics => "Diagnostic",

        LayoutNamed => "Disposition {name}",
        LayoutGeneric => "Disposition générique",
        ConnectionWired => "Filaire",
        ConnectionWireless => "Sans fil",
        BatteryPercent => "Batterie {percent}\u{a0}%",
        PowerCharging => "En charge {percent}\u{a0}%",
        PowerCharged => "Chargée",
        PowerUnknown => "Alimentation inconnue",
        ReportRate => "{rate} Hz",
        ReportRateUnknown => "Bougez un stick pour mesurer la fréquence",

        Sticks => "Sticks",
        LeftStick => "Stick gauche",
        RightStick => "Stick droit",
        Triggers => "Gâchettes",
        LeftTrigger => "Gâchette gauche",
        RightTrigger => "Gâchette droite",
        Axes => "Axes",
        Buttons => "Boutons",
        Events => "Événements",
        NoEvents => "Appuyez sur un bouton pour voir les événements ici",
        EventPressed => "Appuyé",
        EventReleased => "Relâché",
        EventConnected => "Connecté",
        EventDisconnected => "Déconnecté",
        DpadUp => "Haut",
        DpadDown => "Bas",
        DpadLeft => "Gauche",
        DpadRight => "Droite",

        Rumble => "Vibration",
        StrongMotor => "Moteur fort",
        WeakMotor => "Moteur faible",
        Duration => "Durée",
        TestRumble => "Tester la vibration",

        Deadzone => "Zone morte",
        InnerDeadzone => "Intérieure",
        OuterDeadzone => "Extérieure",
        Raw => "Brut",
        Processed => "Traité",
        Circularity => "Circularité",
        CircularityHint => {
            "Faites tourner lentement le stick le long de son bord extérieur, plusieurs fois."
        }
        CircularityCoverage => "Couverture {percent}\u{a0}%",
        CircularityError => "Erreur moyenne {percent}\u{a0}%",
        Drift => "Dérive au repos",
        DriftOk => "Dans la zone morte",
        DriftDetected => "Dérive détectée",
        DriftHint => "Ne touchez pas le stick pour mesurer son décalage au repos.",
        Suggest => "Suggérer",
        Reset => "Réinitialiser",
        ResetAll => "Tout réinitialiser",
        DiagnosticsHint => {
            "Prévisualisez les zones mortes et vérifiez la dérive et l’amplitude de vos sticks. Les réglages sont enregistrés par manette et n’affectent pas les autres applications."
        }

        Appearance => "Apparence",
        Theme => "Thème",
        ThemeSystem => "Système",
        ThemeSystemHint => "Suit le mode clair ou sombre du système",
        ThemeLight => "Clair",
        ThemeDark => "Sombre",
        ThemeDracula => "Dracula",
        ThemeCatppuccin => "Catppuccin",
        ThemeTokyoNight => "Tokyo Night",
        ThemeOneDark => "One Dark",
        ThemeNord => "Nord",
        ThemeGruvbox => "Gruvbox",
        ThemeMonokai => "Monokai",
        ThemeRosePine => "Rosé Pine",
        ThemeEverforest => "Everforest",
        ThemeSolarizedDark => "Solarized Dark",
        ThemeCatppuccinLatte => "Catppuccin Latte",
        ThemeSolarizedLight => "Solarized Light",
        Language => "Langue",
        LanguageSystem => "Langue du système",
        Shortcuts => "Raccourcis clavier",
        ShortcutSwitchTab => "Changer d’onglet",
        ShortcutSwitchDevice => "Manette précédente / suivante",
        ShortcutSettings => "Ouvrir les paramètres",
        ShortcutClose => "Fermer les paramètres",
        ShortcutQuit => "Quitter",
        About => "À propos",
        Version => "Version {version}",
        SettingsLocation => "Fichier de paramètres",
        Close => "Fermer",
    }
}
