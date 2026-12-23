//! Pure formatting helpers for views (unit-tested).

use gamepad_core::layout::{ButtonLabel, Direction, LayoutKind};
use gamepad_core::{Button, Connection, DeviceInfo, PowerState, Timestamp};
use gamepad_i18n::{I18n, TextKey};
use gamepad_ui::icon::IconName;

/// Signed axis value with 3 decimals: `+0.120`, `-1.000` (FR-003-09).
pub fn axis(v: f32) -> String {
    let v = if v.abs() < 0.0005 { 0.0 } else { v };
    format!("{v:+.3}")
}

/// Whole percentage of a `0..=1` value: `37%`.
pub fn percent(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as u32)
}

/// Fill of a raw axis bar in `0..=1`: empty at the minimum, full at the maximum (FR-003-16).
pub fn axis_level(v: f32) -> f32 {
    (v.clamp(-1.0, 1.0) + 1.0) / 2.0
}

/// Translated name of a layout family. Product names are the same in every language.
pub fn layout_name(layout: LayoutKind, i18n: I18n) -> String {
    match layout.name() {
        Some(name) => i18n.fmt(TextKey::LayoutNamed, &[("name", name)]),
        None => i18n.t(TextKey::LayoutGeneric).to_owned(),
    }
}

/// Icon and text of a connection type (FR-001-10).
pub fn connection(connection: Connection) -> (IconName, TextKey) {
    match connection {
        Connection::Wired => (IconName::Plug, TextKey::ConnectionWired),
        Connection::Wireless => (IconName::Wireless, TextKey::ConnectionWireless),
    }
}

/// Icon and text of a battery state, `None` when the charge is not known (FR-001-11).
pub fn battery(power: PowerState, i18n: I18n) -> Option<(IconName, String)> {
    Some(match power {
        PowerState::Unknown | PowerState::Wired => return None,
        PowerState::Discharging(p) => (
            IconName::Battery,
            i18n.fmt(TextKey::BatteryPercent, &[("percent", &p.to_string())]),
        ),
        PowerState::Charging(p) => (
            IconName::BatteryCharging,
            i18n.fmt(TextKey::PowerCharging, &[("percent", &p.to_string())]),
        ),
        PowerState::Charged => (
            IconName::BatteryCharging,
            i18n.t(TextKey::PowerCharged).to_owned(),
        ),
    })
}

/// Header badges: the connection, then the battery. Never empty: with neither
/// known it says so (FR-001-11).
pub fn status(info: &DeviceInfo, i18n: I18n) -> Vec<(IconName, String)> {
    let connection = info.connection().map(|c| {
        let (icon, key) = connection(c);
        (icon, i18n.t(key).to_owned())
    });
    let mut out: Vec<_> = connection
        .into_iter()
        .chain(battery(info.power, i18n))
        .collect();
    if out.is_empty() {
        out.push((IconName::Info, i18n.t(TextKey::PowerUnknown).to_owned()));
    }
    out
}

/// How a button is shown in chips and the event log: text, or an icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChipLabel {
    /// Plain text.
    Text(String),
    /// Icon (PlayStation shapes, d-pad arrows) plus accessible name.
    Icon(IconName, String),
}

/// Chip label of `button` on `layout`.
pub fn chip_label(layout: LayoutKind, button: Button, i18n: I18n) -> ChipLabel {
    use gamepad_core::layout::FaceShape;
    match layout.label(button) {
        ButtonLabel::Text(t) => ChipLabel::Text(t.to_owned()),
        ButtonLabel::Face(shape) => ChipLabel::Icon(
            match shape {
                FaceShape::Cross => IconName::ShapeCross,
                FaceShape::Circle => IconName::ShapeCircle,
                FaceShape::Square => IconName::ShapeSquare,
                FaceShape::Triangle => IconName::ShapeTriangle,
            },
            format!("{shape:?}"),
        ),
        ButtonLabel::Arrow(dir) => {
            let (icon, key) = match dir {
                Direction::Up => (IconName::ChevronUp, TextKey::DpadUp),
                Direction::Down => (IconName::ChevronDown, TextKey::DpadDown),
                Direction::Left => (IconName::ChevronLeft, TextKey::DpadLeft),
                Direction::Right => (IconName::ChevronRight, TextKey::DpadRight),
            };
            ChipLabel::Icon(icon, i18n.t(key).to_owned())
        }
    }
}

/// Time between two log entries: `+12 ms`, `+1.25 s`, `+3 min` (FR-003-10).
pub fn delta(newer: Timestamp, older: Timestamp) -> String {
    let us = newer.micros_since(older);
    if us < 1_000_000 {
        format!("+{} ms", us / 1_000)
    } else if us < 60_000_000 {
        format!("+{:.2} s", us as f64 / 1e6)
    } else {
        format!("+{} min", us / 60_000_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gamepad_core::{Bus, Guid};
    use gamepad_i18n::Language;

    #[test]
    fn layout_names_are_built_from_the_product_name() {
        // FR-006-05
        let i18n = I18n::new(gamepad_i18n::Language::PtBr);
        assert_eq!(layout_name(LayoutKind::WiiUPro, i18n), "Layout Wii U Pro");
        assert_eq!(layout_name(LayoutKind::Generic, i18n), "Layout genérico");
    }

    #[test]
    fn axis_has_sign_and_three_decimals() {
        // FR-003-09
        assert_eq!(axis(0.12), "+0.120");
        assert_eq!(axis(-1.0), "-1.000");
        assert_eq!(axis(-0.0001), "+0.000", "no negative zero");
    }

    #[test]
    fn percent_rounds_and_clamps() {
        // FR-003-09
        assert_eq!(percent(0.374), "37%");
        assert_eq!(percent(2.0), "100%");
        assert_eq!(percent(-1.0), "0%");
    }

    #[test]
    fn axis_level_goes_from_empty_to_full() {
        // FR-003-16
        assert_eq!(percent(axis_level(-1.0)), "0%");
        assert_eq!(percent(axis_level(0.0)), "50%");
        assert_eq!(percent(axis_level(1.0)), "100%");
    }

    #[test]
    fn status_shows_connection_and_battery() {
        // FR-001-10, FR-001-11
        let i18n = I18n::new(Language::En);
        let texts = |bus, power| {
            let info = DeviceInfo {
                name: "Pad".into(),
                vendor_id: None,
                product_id: None,
                guid: Guid::default(),
                layout: LayoutKind::Xbox,
                bus,
                power,
                ff_supported: false,
            };
            status(&info, i18n)
        };
        let wireless = (IconName::Wireless, "Wireless".to_owned());
        assert_eq!(
            texts(Bus::Bluetooth, PowerState::Discharging(80)),
            [wireless.clone(), (IconName::Battery, "Battery 80%".into())]
        );
        assert_eq!(texts(Bus::Bluetooth, PowerState::Unknown), [wireless]);
        assert_eq!(
            texts(Bus::Usb, PowerState::Wired),
            [(IconName::Plug, "Wired".into())]
        );
        assert_eq!(
            texts(Bus::Unknown, PowerState::Unknown),
            [(IconName::Info, "Power unknown".into())]
        );
    }

    #[test]
    fn chip_labels_follow_layout() {
        // FR-003-07
        let i18n = I18n::new(Language::PtBr);
        assert_eq!(
            chip_label(LayoutKind::Xbox, Button::South, i18n),
            ChipLabel::Text("A".into())
        );
        assert!(matches!(
            chip_label(LayoutKind::PlayStation, Button::South, i18n),
            ChipLabel::Icon(IconName::ShapeCross, _)
        ));
        assert_eq!(
            chip_label(LayoutKind::Generic, Button::DPadUp, i18n),
            ChipLabel::Icon(IconName::ChevronUp, "Cima".into())
        );
    }

    #[test]
    fn deltas() {
        // FR-003-10
        assert_eq!(delta(Timestamp(12_500), Timestamp(0)), "+12 ms");
        assert_eq!(delta(Timestamp(1_250_000), Timestamp(0)), "+1.25 s");
        assert_eq!(delta(Timestamp(180_000_000), Timestamp(0)), "+3 min");
    }
}
