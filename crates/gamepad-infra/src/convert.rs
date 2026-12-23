//! gilrs → core conversions (FR-002-05, FR-002-10). The only place gilrs naming
//! is translated; bumpers/triggers get unambiguous core names.

use gamepad_core::{Axis, Bus, Button, Guid, PowerState};

/// Maps a gilrs button to a core button; unknown/extra buttons are ignored.
pub(crate) fn button(b: gilrs::Button) -> Option<Button> {
    use gilrs::Button as G;
    Some(match b {
        G::South => Button::South,
        G::East => Button::East,
        G::West => Button::West,
        G::North => Button::North,
        G::LeftTrigger => Button::LeftBumper,
        G::RightTrigger => Button::RightBumper,
        G::LeftTrigger2 => Button::LeftTrigger,
        G::RightTrigger2 => Button::RightTrigger,
        G::Select => Button::Select,
        G::Start => Button::Start,
        G::Mode => Button::Mode,
        G::LeftThumb => Button::LeftStick,
        G::RightThumb => Button::RightStick,
        G::DPadUp => Button::DPadUp,
        G::DPadDown => Button::DPadDown,
        G::DPadLeft => Button::DPadLeft,
        G::DPadRight => Button::DPadRight,
        G::Z => Button::Capture, // see `mappings::sdl_mappings` (FR-008-17)
        G::C | G::Unknown => return None,
    })
}

/// Splits a d-pad axis (hat) into its two opposite buttons, `None` for other axes
/// (FR-002-13). Both values derive from the axis alone, so a release can never be
/// missed: centring the hat releases both, flipping it releases the opposite one.
pub(crate) fn dpad(a: gilrs::Axis, value: f32) -> Option<[(Button, f32); 2]> {
    let (negative, positive) = match a {
        gilrs::Axis::DPadX => (Button::DPadLeft, Button::DPadRight),
        gilrs::Axis::DPadY => (Button::DPadDown, Button::DPadUp),
        _ => return None,
    };
    Some([(negative, (-value).max(0.0)), (positive, value.max(0.0))])
}

/// Maps a gilrs axis to a core axis. D-pad axes are buttons in core, see [`dpad`].
pub(crate) fn axis(a: gilrs::Axis) -> Option<Axis> {
    use gilrs::Axis as G;
    Some(match a {
        G::LeftStickX => Axis::LeftStickX,
        G::LeftStickY => Axis::LeftStickY,
        G::RightStickX => Axis::RightStickX,
        G::RightStickY => Axis::RightStickY,
        G::LeftZ => Axis::LeftTriggerAxis,
        G::RightZ => Axis::RightTriggerAxis,
        G::DPadX | G::DPadY | G::Unknown => return None,
    })
}

/// Transport stored in the first two bytes of an SDL GUID (FR-001-10). Only Linux
/// fills it in; gilrs hard-codes USB on Windows and macOS.
pub(crate) fn bus(guid: Guid) -> Bus {
    if cfg!(target_os = "linux") {
        linux_bus(guid)
    } else {
        Bus::Unknown
    }
}

/// `BUS_USB` / `BUS_BLUETOOTH` of `linux/input.h`, little-endian.
fn linux_bus(guid: Guid) -> Bus {
    match u16::from_le_bytes([guid.0[0], guid.0[1]]) {
        0x03 => Bus::Usb,
        0x05 => Bus::Bluetooth,
        _ => Bus::Unknown,
    }
}

/// Maps gilrs power info. On Linux gilrs says `Wired` whenever the kernel exposes no
/// battery, which over Bluetooth only means that the charge is unknown (FR-001-11).
pub(crate) fn power(p: gilrs::PowerInfo, bus: Bus) -> PowerState {
    match p {
        gilrs::PowerInfo::Wired if bus == Bus::Bluetooth => PowerState::Unknown,
        gilrs::PowerInfo::Unknown => PowerState::Unknown,
        gilrs::PowerInfo::Wired => PowerState::Wired,
        gilrs::PowerInfo::Discharging(n) => PowerState::Discharging(n.min(100)),
        gilrs::PowerInfo::Charging(n) => PowerState::Charging(n.min(100)),
        gilrs::PowerInfo::Charged => PowerState::Charged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bumpers_and_triggers_get_core_names() {
        // FR-002-05
        assert_eq!(button(gilrs::Button::LeftTrigger), Some(Button::LeftBumper));
        assert_eq!(
            button(gilrs::Button::RightTrigger),
            Some(Button::RightBumper)
        );
        assert_eq!(
            button(gilrs::Button::LeftTrigger2),
            Some(Button::LeftTrigger)
        );
        assert_eq!(
            button(gilrs::Button::RightTrigger2),
            Some(Button::RightTrigger)
        );
        assert_eq!(axis(gilrs::Axis::LeftZ), Some(Axis::LeftTriggerAxis));
    }

    #[test]
    fn every_core_button_has_a_gilrs_source() {
        // FR-002-05
        let all = [
            gilrs::Button::South,
            gilrs::Button::East,
            gilrs::Button::West,
            gilrs::Button::North,
            gilrs::Button::LeftTrigger,
            gilrs::Button::RightTrigger,
            gilrs::Button::LeftTrigger2,
            gilrs::Button::RightTrigger2,
            gilrs::Button::Select,
            gilrs::Button::Start,
            gilrs::Button::Mode,
            gilrs::Button::LeftThumb,
            gilrs::Button::RightThumb,
            gilrs::Button::DPadUp,
            gilrs::Button::DPadDown,
            gilrs::Button::DPadLeft,
            gilrs::Button::DPadRight,
            gilrs::Button::Z,
        ];
        let mut mapped: Vec<Button> = all.iter().filter_map(|b| button(*b)).collect();
        mapped.sort();
        mapped.dedup();
        assert_eq!(mapped.len(), Button::COUNT);
    }

    #[test]
    fn dpad_releases_when_the_hat_centres_or_flips() {
        // FR-002-13
        let mut input = gamepad_core::input::InputState::default();
        let mut hat = |axis, value| {
            for (b, v) in dpad(axis, value).unwrap() {
                input.set_button(b, v);
            }
            Button::ALL
                .iter()
                .copied()
                .filter(|b| input.pressed(*b))
                .collect::<Vec<_>>()
        };
        use gilrs::Axis::{DPadX, DPadY};
        for (axis, value, pressed) in [
            (DPadX, -1.0, Button::DPadLeft),
            (DPadX, 1.0, Button::DPadRight), // flip without passing the centre
            (DPadX, -1.0, Button::DPadLeft),
        ] {
            assert_eq!(hat(axis, value), vec![pressed]);
        }
        assert_eq!(hat(DPadX, 0.0), vec![]);
        assert_eq!(hat(DPadY, 1.0), vec![Button::DPadUp]);
        assert_eq!(hat(DPadY, -1.0), vec![Button::DPadDown]);
        assert_eq!(hat(DPadY, 0.0), vec![]);
        assert_eq!(dpad(gilrs::Axis::LeftStickX, 1.0), None);
    }

    #[test]
    fn unknown_inputs_are_ignored() {
        // FR-002-10
        assert_eq!(button(gilrs::Button::Unknown), None);
        assert_eq!(button(gilrs::Button::C), None);
        assert_eq!(axis(gilrs::Axis::Unknown), None);
        assert_eq!(axis(gilrs::Axis::DPadX), None);
    }

    #[test]
    fn power_is_clamped() {
        // FR-001-07
        assert_eq!(
            power(gilrs::PowerInfo::Discharging(150), Bus::Usb),
            PowerState::Discharging(100)
        );
        assert_eq!(power(gilrs::PowerInfo::Wired, Bus::Usb), PowerState::Wired);
    }

    #[test]
    fn bluetooth_is_never_wired() {
        // FR-001-11
        assert_eq!(
            power(gilrs::PowerInfo::Wired, Bus::Bluetooth),
            PowerState::Unknown
        );
        assert_eq!(
            power(gilrs::PowerInfo::Discharging(77), Bus::Bluetooth),
            PowerState::Discharging(77)
        );
    }

    #[test]
    fn bus_is_read_from_the_guid() {
        // FR-001-10: 050000005e040000130b000023050000 is an Xbox Series pad over Bluetooth
        let guid = |bus: u8| {
            Guid([
                bus, 0, 0, 0, 0x5e, 0x04, 0, 0, 0x13, 0x0b, 0, 0, 0x23, 0x05, 0, 0,
            ])
        };
        assert_eq!(linux_bus(guid(5)), Bus::Bluetooth);
        assert_eq!(linux_bus(guid(3)), Bus::Usb);
        assert_eq!(linux_bus(guid(6)), Bus::Unknown);
    }
}
