//! Device identity and metadata (spec 001).

use crate::layout::LayoutKind;
use std::fmt::Write as _;

/// Runtime id of a connected device, assigned by the backend. Never shown to users
/// and never persisted (FR-001-07); use [`Guid`] for persistence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceId(pub u32);

/// SDL-compatible 128-bit device GUID (stable across reconnects of the same model).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Guid(pub [u8; 16]);

impl Guid {
    /// Lower-case hexadecimal representation (32 chars), used as settings key.
    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(32);
        for b in self.0 {
            let _ = write!(s, "{b:02x}");
        }
        s
    }
}

/// Transport the OS reports for a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bus {
    /// The OS or backend does not tell.
    #[default]
    Unknown,
    /// USB.
    Usb,
    /// Bluetooth.
    Bluetooth,
}

/// How a device is connected, see [`DeviceInfo::connection`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    /// By cable.
    Wired,
    /// By radio.
    Wireless,
}

/// Power / battery state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerState {
    /// Unknown.
    #[default]
    Unknown,
    /// No battery, powered by cable.
    Wired,
    /// Running on battery with the given percentage.
    Discharging(u8),
    /// Charging, with the given percentage.
    Charging(u8),
    /// Fully charged.
    Charged,
}

/// Metadata of a connected device.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    /// Display name (SDL mapping name if available, else OS name).
    pub name: String,
    /// USB vendor id, if known.
    pub vendor_id: Option<u16>,
    /// USB product id, if known.
    pub product_id: Option<u16>,
    /// Stable GUID.
    pub guid: Guid,
    /// Visual layout family (resolved by spec 008 rules).
    pub layout: LayoutKind,
    /// Transport.
    pub bus: Bus,
    /// Power state.
    pub power: PowerState,
    /// Whether rumble is supported.
    pub ff_supported: bool,
}

impl DeviceInfo {
    /// `VID:PID` as `045e:0b13`, or `None` when either id is unknown (FR-001-07).
    pub fn vid_pid(&self) -> Option<String> {
        format_vid_pid(self.vendor_id, self.product_id)
    }

    /// Wired or wireless, or `None` when it cannot be told (FR-001-10). Bluetooth
    /// wins; then the power state, because a pad running on its battery has no cable.
    pub fn connection(&self) -> Option<Connection> {
        match (self.bus, self.power) {
            (Bus::Bluetooth, _) | (_, PowerState::Discharging(_)) => Some(Connection::Wireless),
            (Bus::Usb, _) | (_, PowerState::Wired | PowerState::Charging(_)) => {
                Some(Connection::Wired)
            }
            (Bus::Unknown, PowerState::Unknown | PowerState::Charged) => None,
        }
    }
}

/// Formats vendor/product ids as two 4-digit lower-case hex numbers (FR-001-07).
pub fn format_vid_pid(vendor: Option<u16>, product: Option<u16>) -> Option<String> {
    Some(format!("{:04x}:{:04x}", vendor?, product?))
}

#[cfg(test)]
pub(crate) fn test_info(name: &str) -> DeviceInfo {
    DeviceInfo {
        name: name.to_owned(),
        vendor_id: Some(0x045e),
        product_id: Some(0x0b13),
        guid: Guid([name.len() as u8; 16]),
        layout: LayoutKind::Xbox,
        bus: Bus::Usb,
        power: PowerState::Wired,
        ff_supported: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vid_pid_is_zero_padded_hex() {
        // FR-001-07 (BUG-14)
        assert_eq!(
            format_vid_pid(Some(0x45e), Some(0xb13)).as_deref(),
            Some("045e:0b13")
        );
        assert_eq!(format_vid_pid(None, Some(1)), None);
        assert_eq!(format_vid_pid(Some(1), None), None);
    }

    #[test]
    fn connection_comes_from_bus_then_power() {
        // FR-001-10
        let connection = |bus, power| {
            DeviceInfo {
                bus,
                power,
                ..test_info("pad")
            }
            .connection()
        };
        let (wired, wireless) = (Some(Connection::Wired), Some(Connection::Wireless));
        assert_eq!(connection(Bus::Bluetooth, PowerState::Unknown), wireless);
        assert_eq!(
            connection(Bus::Bluetooth, PowerState::Charging(40)),
            wireless
        );
        assert_eq!(connection(Bus::Usb, PowerState::Wired), wired);
        assert_eq!(connection(Bus::Usb, PowerState::Charged), wired);
        assert_eq!(connection(Bus::Usb, PowerState::Discharging(80)), wireless);
        assert_eq!(connection(Bus::Unknown, PowerState::Wired), wired);
        assert_eq!(connection(Bus::Unknown, PowerState::Charging(40)), wired);
        assert_eq!(
            connection(Bus::Unknown, PowerState::Discharging(80)),
            wireless
        );
        assert_eq!(connection(Bus::Unknown, PowerState::Charged), None);
        assert_eq!(connection(Bus::Unknown, PowerState::Unknown), None);
    }

    #[test]
    fn guid_hex_is_32_lowercase_chars() {
        // FR-004-09
        let g = Guid([0xAB; 16]);
        assert_eq!(g.to_hex(), "ab".repeat(16));
    }
}
