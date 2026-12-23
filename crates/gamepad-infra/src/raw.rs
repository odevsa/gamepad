//! Raw controls of unrecognised devices (FR-002-14, FR-002-15, FR-008-12).

use gamepad_core::raw::RawControls;
use gamepad_core::{DeviceId, Guid, InputEvent, LayoutKind, Timestamp};
use gilrs::{EventType, Gamepad};

/// Whether a device must be listed control by control instead of drawn as a pad
/// (FR-008-12). Windows gives an all-zero GUID to pads it already standardises.
pub(crate) fn is_unrecognised(layout: LayoutKind, has_sdl_mapping: bool, guid: Guid) -> bool {
    layout == LayoutKind::Generic && !has_sdl_mapping && guid != Guid::default()
}

/// The controls `gamepad` has, with their current values where the OS tells.
pub(crate) fn controls(gamepad: &Gamepad<'_>) -> RawControls {
    #[cfg(target_os = "linux")]
    match linux::declared(gamepad) {
        Ok(controls) => return controls,
        Err(e) => log::warn!("cannot read the controls of {}: {e}", gamepad.os_name()),
    }
    mapped(gamepad)
}

/// The controls gilrs found a gamepad meaning for: all it tells before they are used.
fn mapped(gamepad: &Gamepad<'_>) -> RawControls {
    use gilrs::{Axis as A, Button as B};
    let buttons = [
        B::South,
        B::East,
        B::North,
        B::West,
        B::C,
        B::Z,
        B::LeftTrigger,
        B::LeftTrigger2,
        B::RightTrigger,
        B::RightTrigger2,
        B::Select,
        B::Start,
        B::Mode,
        B::LeftThumb,
        B::RightThumb,
        B::DPadUp,
        B::DPadDown,
        B::DPadLeft,
        B::DPadRight,
    ];
    let axes = [
        A::LeftStickX,
        A::LeftStickY,
        A::LeftZ,
        A::RightStickX,
        A::RightStickY,
        A::RightZ,
        A::DPadX,
        A::DPadY,
    ];
    let mut controls = RawControls::default();
    let codes = buttons
        .iter()
        .filter_map(|b| gamepad.button_code(*b))
        .chain(axes.iter().filter_map(|a| gamepad.axis_code(*a)));
    for code in codes {
        if is_axis(gamepad, code) {
            controls.set_axis(code.into_u32(), 0.0);
        } else {
            controls.set_button(code.into_u32(), 0.0);
        }
    }
    controls
}

/// gilrs only knows a deadzone for axes.
fn is_axis(gamepad: &Gamepad<'_>, code: gilrs::ev::Code) -> bool {
    gamepad.deadzone(code).is_some()
}

/// Raw version of a gilrs event, `None` when it carries no value.
pub(crate) fn event(
    gamepad: &Gamepad<'_>,
    id: DeviceId,
    event: EventType,
    at: Timestamp,
) -> Option<InputEvent> {
    let (code, value) = match event {
        // Some axes are pressure-sensitive buttons for gilrs.
        EventType::ButtonChanged(_, value, code) if is_axis(gamepad, code) => {
            (code, value * 2.0 - 1.0)
        }
        EventType::ButtonChanged(_, value, code) => {
            return Some(InputEvent::RawButton {
                id,
                code: code.into_u32(),
                value,
                at,
            });
        }
        EventType::AxisChanged(axis, value, code) => (code, hardware_direction(axis, value)),
        _ => return None,
    };
    Some(InputEvent::RawAxis {
        id,
        code: code.into_u32(),
        value,
        at,
    })
}

/// Undoes the inversion gilrs applies so that Y points up.
fn hardware_direction(axis: gilrs::Axis, value: f32) -> f32 {
    use gilrs::Axis::{DPadY, LeftStickY, RightStickY};
    match axis {
        LeftStickY | RightStickY | DPadY => -value,
        _ => value,
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{Gamepad, RawControls};
    use evdev::{Device, EventType, KeyCode};
    use gamepad_core::raw::RawControl;
    use gilrs::LinuxGamepadExt;
    use std::io;

    /// Everything the kernel declares for the device.
    pub(super) fn declared(gamepad: &Gamepad<'_>) -> io::Result<RawControls> {
        let device = Device::open(gamepad.devpath())?;
        let axes = device
            .get_absinfo()?
            .map(|(axis, info)| RawControl {
                code: code(EventType::ABSOLUTE, axis.0),
                value: position(info.value(), info.minimum(), info.maximum()),
            })
            .collect();
        let pressed = device.get_key_state()?;
        let mut keys: Vec<u16> = device
            .supported_keys()
            .into_iter()
            .flat_map(|keys| keys.iter().map(|k| k.0))
            .collect();
        joystick_order(&mut keys);
        let buttons = keys
            .into_iter()
            .map(|key| RawControl {
                code: code(EventType::KEY, key),
                value: f32::from(u8::from(pressed.contains(KeyCode(key)))),
            })
            .collect();
        Ok(RawControls::new(axes, buttons))
    }

    /// Same packing as `gilrs::ev::Code::into_u32`.
    fn code(kind: EventType, code: u16) -> u32 {
        (u32::from(kind.0) << 16) | u32::from(code)
    }

    /// Joystick buttons first, then the rest, like SDL: button 1 is HID button 1.
    fn joystick_order(keys: &mut [u16]) {
        const BTN_JOYSTICK: u16 = 0x120;
        keys.sort_unstable_by_key(|k| (*k < BTN_JOYSTICK, *k));
    }

    /// `value` mapped from `min..=max` to `-1..=1`.
    fn position(value: i32, min: i32, max: i32) -> f32 {
        let range = f64::from(max) - f64::from(min);
        if range <= 0.0 {
            return 0.0;
        }
        ((f64::from(value) - f64::from(min)) / range * 2.0 - 1.0) as f32
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn joystick_buttons_come_before_other_keys() {
            // FR-002-15: 0x2c0 is HID button 17 of a gamepad
            let mut keys = [0x100, 0x2c0, 0x131, 0x1e, 0x130];
            joystick_order(&mut keys);
            assert_eq!(keys, [0x130, 0x131, 0x2c0, 0x1e, 0x100]);
        }

        #[test]
        fn positions_cover_the_declared_range() {
            // FR-002-14
            assert_eq!(position(0, 0, 4095), -1.0);
            assert_eq!(position(4095, 0, 4095), 1.0);
            assert_eq!(position(0, -127, 127), 0.0);
            assert_eq!(position(i32::MIN, i32::MIN, i32::MAX), -1.0);
            assert_eq!(position(3, 3, 3), 0.0, "empty range");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unmapped_generic_devices_are_unrecognised() {
        // FR-008-12
        let guid = Guid([5; 16]);
        assert!(is_unrecognised(LayoutKind::Generic, false, guid));
        assert!(!is_unrecognised(LayoutKind::Generic, true, guid));
        assert!(!is_unrecognised(LayoutKind::Xbox, false, guid));
        assert!(!is_unrecognised(
            LayoutKind::Generic,
            false,
            Guid::default()
        ));
    }

    #[test]
    fn vertical_axes_keep_the_hardware_direction() {
        // FR-002-14
        assert_eq!(hardware_direction(gilrs::Axis::LeftStickY, 0.5), -0.5);
        assert_eq!(hardware_direction(gilrs::Axis::LeftStickX, 0.5), 0.5);
        assert_eq!(hardware_direction(gilrs::Axis::Unknown, 0.5), 0.5);
    }
}
