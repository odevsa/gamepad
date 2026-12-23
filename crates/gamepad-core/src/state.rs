//! [`AppState`]: the single source of truth of the running app, and its reducer.
//!
//! Views read `&AppState`; every change goes through [`AppState::apply`], which
//! returns side effects as data ([`Effect`]) for the presentation layer to run.

use crate::device::{DeviceId, DeviceInfo};
use crate::diagnostics::{CircularityTracker, Deadzone, suggest_inner};
use crate::event_log::{EventLog, LogEntry, LogKind};
use crate::input::{Axis, Edge, InputEvent, InputState, Side, Stick, Timestamp, Vec2};
use crate::rate::RateMeter;
use crate::raw::RawControls;
use crate::settings::{DeadzoneControl, DeviceSettings, Settings};
use gamepad_i18n::LanguagePreference;
use gamepad_theme::ThemePreference;

/// Main content tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// Live drawing and values.
    #[default]
    Tester,
    /// Deadzones, circularity, drift.
    Diagnostics,
}

impl Tab {
    /// Tabs in display order.
    pub const ALL: [Tab; 2] = [Tab::Tester, Tab::Diagnostics];
}

/// Rumble test parameters (spec 009).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RumbleConfig {
    /// Strong motor magnitude `0..=1`.
    pub strong: f32,
    /// Weak motor magnitude `0..=1`.
    pub weak: f32,
    /// Duration in milliseconds.
    pub duration_ms: u32,
}

impl RumbleConfig {
    /// Duration presets (FR-009-01).
    pub const DURATIONS_MS: [u32; 3] = [250, 1000, 3000];

    /// Magnitude as the `u16` expected by drivers (FR-009-04).
    pub fn to_u16(magnitude: f32) -> u16 {
        (magnitude.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16
    }
}

impl Default for RumbleConfig {
    fn default() -> Self {
        Self {
            strong: 0.6,
            weak: 0.4,
            duration_ms: 1000,
        }
    }
}

/// A connected device and its live state.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    /// Runtime id.
    pub id: DeviceId,
    /// Metadata.
    pub info: DeviceInfo,
    /// Raw input.
    pub input: InputState,
    /// Raw controls, only for unrecognised devices (FR-002-14).
    pub raw: Option<RawControls>,
    /// Report rate.
    pub rate: RateMeter,
    /// Circularity tracking per stick (runtime only).
    pub circularity: [CircularityTracker; 2],
}

impl Device {
    fn new(id: DeviceId, info: DeviceInfo) -> Self {
        Self {
            id,
            info,
            input: InputState::default(),
            raw: None,
            rate: RateMeter::default(),
            circularity: [CircularityTracker::default(), CircularityTracker::default()],
        }
    }
}

/// Everything that can happen to the app.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// An event from the input backend.
    Input(InputEvent),
    /// Select a device (FR-001-06).
    SelectDevice(DeviceId),
    /// Select the next device, wrapping (FR-001-06).
    SelectNext,
    /// Select the previous device, wrapping (FR-001-06).
    SelectPrevious,
    /// Switch the content tab.
    SetTab(Tab),
    /// Open the settings view (FR-007-06).
    OpenSettings,
    /// Close the settings view.
    CloseSettings,
    /// Change theme preference.
    SetTheme(ThemePreference),
    /// Change language preference.
    SetLanguage(LanguagePreference),
    /// Change a deadzone of the selected device.
    SetDeadzone(DeadzoneControl, Deadzone),
    /// Set the inner deadzone of a stick from its resting drift (FR-004-08).
    SuggestDeadzone(Stick),
    /// Restore one control's default deadzone (FR-004-10).
    ResetDeadzone(DeadzoneControl),
    /// Restore every deadzone and circularity of the selected device (FR-004-10).
    ResetDevice,
    /// Clear a stick's circularity samples (FR-004-06).
    ResetCircularity(Stick),
    /// Change rumble parameters.
    SetRumble(RumbleConfig),
    /// Play rumble on the selected device (FR-009-03).
    TestRumble,
}

/// A side effect requested by the reducer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// Settings changed and must be persisted (debounced by the runner).
    PersistSettings,
    /// Play a rumble effect.
    Rumble {
        /// Target device.
        id: DeviceId,
        /// Strong motor `0..=1`.
        strong: f32,
        /// Weak motor `0..=1`.
        weak: f32,
        /// Duration in ms.
        duration_ms: u32,
    },
}

/// The application state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AppState {
    devices: Vec<Device>,
    selected: Option<DeviceId>,
    tab: Tab,
    settings_open: bool,
    settings: Settings,
    log: EventLog,
    rumble: RumbleConfig,
}

impl AppState {
    /// New state with loaded settings.
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    // ── Queries ────────────────────────────────────────────────────────────

    /// Connected devices in connection order (FR-001-03).
    pub fn devices(&self) -> &[Device] {
        &self.devices
    }

    /// Selected device id.
    pub fn selected_id(&self) -> Option<DeviceId> {
        self.selected
    }

    /// Selected device.
    pub fn selected(&self) -> Option<&Device> {
        self.selected.and_then(|id| self.device(id))
    }

    /// Device by id.
    pub fn device(&self, id: DeviceId) -> Option<&Device> {
        self.devices.iter().find(|d| d.id == id)
    }

    /// Current tab.
    pub fn tab(&self) -> Tab {
        self.tab
    }

    /// Whether the settings view is open.
    pub fn settings_open(&self) -> bool {
        self.settings_open
    }

    /// User settings.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Event log.
    pub fn log(&self) -> &EventLog {
        &self.log
    }

    /// Rumble parameters.
    pub fn rumble(&self) -> RumbleConfig {
        self.rumble
    }

    /// Deadzone settings of a device.
    pub fn device_settings(&self, device: &Device) -> DeviceSettings {
        self.settings.device(&device.info.guid.to_hex())
    }

    /// Stick value after the device's deadzone (FR-004-01).
    pub fn processed_stick(&self, device: &Device, stick: Stick) -> Vec2 {
        self.device_settings(device)
            .get(DeadzoneControl::Stick(stick))
            .apply_radial(device.input.stick(stick))
    }

    /// Trigger value after the device's deadzone (FR-004-02).
    pub fn processed_trigger(&self, device: &Device, side: Side) -> f32 {
        self.device_settings(device)
            .get(DeadzoneControl::Trigger(side))
            .apply_linear(device.input.trigger(side))
    }

    // ── Reducer ────────────────────────────────────────────────────────────

    /// Applies an action and returns the side effect it requires, if any.
    pub fn apply(&mut self, action: Action) -> Option<Effect> {
        match action {
            Action::Input(event) => {
                self.apply_input(event);
                None
            }
            Action::SelectDevice(id) => {
                if self.device(id).is_some() {
                    self.selected = Some(id);
                    self.settings_open = false; // keeps the current tab
                }
                None
            }
            Action::SelectNext => {
                self.select_relative(1);
                None
            }
            Action::SelectPrevious => {
                self.select_relative(-1);
                None
            }
            Action::SetTab(tab) => {
                self.tab = tab;
                self.settings_open = false;
                None
            }
            Action::OpenSettings => {
                self.settings_open = true;
                None
            }
            Action::CloseSettings => {
                self.settings_open = false;
                None
            }
            Action::SetTheme(theme) => self.change_settings(|s| s.theme = theme),
            Action::SetLanguage(language) => self.change_settings(|s| s.language = language),
            Action::SetDeadzone(control, deadzone) => {
                self.change_selected_device(|d| *d.get_mut(control) = deadzone.sanitized())
            }
            Action::SuggestDeadzone(stick) => {
                let resting = self.selected()?.input.stick(stick);
                let control = DeadzoneControl::Stick(stick);
                self.change_selected_device(|d| {
                    let current = d.get(control);
                    *d.get_mut(control) = Deadzone {
                        inner: suggest_inner(resting),
                        ..current
                    }
                    .sanitized();
                })
            }
            Action::ResetDeadzone(control) => {
                self.change_selected_device(|d| *d.get_mut(control) = control.default_deadzone())
            }
            Action::ResetDevice => {
                let id = self.selected?;
                if let Some(device) = self.devices.iter_mut().find(|d| d.id == id) {
                    device
                        .circularity
                        .iter_mut()
                        .for_each(CircularityTracker::reset);
                }
                let key = self.selected()?.info.guid.to_hex();
                self.settings
                    .devices
                    .remove(&key)
                    .map(|_| Effect::PersistSettings)
            }
            Action::ResetCircularity(stick) => {
                let id = self.selected?;
                if let Some(device) = self.devices.iter_mut().find(|d| d.id == id) {
                    device.circularity[stick.index()].reset();
                }
                None
            }
            Action::SetRumble(config) => {
                self.rumble = RumbleConfig {
                    strong: config.strong.clamp(0.0, 1.0),
                    weak: config.weak.clamp(0.0, 1.0),
                    duration_ms: config.duration_ms.clamp(1, 10_000),
                };
                None
            }
            Action::TestRumble => {
                let device = self.selected()?;
                device.info.ff_supported.then_some(Effect::Rumble {
                    id: device.id,
                    strong: self.rumble.strong,
                    weak: self.rumble.weak,
                    duration_ms: self.rumble.duration_ms,
                })
            }
        }
    }

    /// Applies many input events in order (FR-002-04). Input events never produce
    /// effects, so this returns nothing.
    pub fn apply_batch(&mut self, events: impl IntoIterator<Item = InputEvent>) {
        for event in events {
            self.apply_input(event);
        }
    }

    fn apply_input(&mut self, event: InputEvent) {
        match event {
            InputEvent::Connected { id, info, at } => {
                let name = info.name.clone();
                if let Some(device) = self.devices.iter_mut().find(|d| d.id == id) {
                    device.info = info; // FR-001-02
                } else {
                    self.devices.push(Device::new(id, info)); // FR-001-03
                    self.log.push(LogEntry {
                        at,
                        device: id,
                        kind: LogKind::Connected(name),
                    });
                }
                if self.selected.is_none() {
                    self.selected = Some(id); // FR-001-04
                }
            }
            InputEvent::Disconnected { id, at } => {
                let Some(index) = self.devices.iter().position(|d| d.id == id) else {
                    return;
                };
                let removed = self.devices.remove(index);
                self.log.push(LogEntry {
                    at,
                    device: id,
                    kind: LogKind::Disconnected(removed.info.name),
                });
                if self.selected == Some(id) {
                    // FR-001-05: next, else previous, else none.
                    self.selected = self
                        .devices
                        .get(index)
                        .or_else(|| index.checked_sub(1).and_then(|i| self.devices.get(i)))
                        .map(|d| d.id);
                }
            }
            InputEvent::Button {
                id,
                button,
                value,
                at,
            } => {
                let Some(device) = self.devices.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                device.rate.record(at);
                if !device.info.layout.has_button(button) {
                    return; // FR-008-17
                }
                let edge = device.input.set_button(button, value);
                // FR-002-16: an unrecognised device logs its raw buttons instead.
                if let Some(edge) = edge
                    && device.raw.is_none()
                {
                    self.log.push(log_edge(at, id, button, edge));
                }
            }
            InputEvent::Axis {
                id,
                axis,
                value,
                at,
            } => {
                let Some(device) = self.devices.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                device.rate.record(at);
                let edge = device.input.set_axis(axis, value);
                let stick = match axis {
                    Axis::LeftStickX | Axis::LeftStickY => Some(Side::Left),
                    Axis::RightStickX | Axis::RightStickY => Some(Side::Right),
                    _ => None,
                };
                if let Some(stick) = stick {
                    let v = device.input.stick(stick);
                    device.circularity[stick.index()].record(v);
                }
                if let Some(edge) = edge
                    && device.raw.is_none()
                {
                    let side = if axis == Axis::LeftTriggerAxis {
                        Side::Left
                    } else {
                        Side::Right
                    };
                    self.log
                        .push(log_edge(at, id, crate::input::Button::trigger(side), edge));
                }
            }
            InputEvent::RawControls { id, controls } => {
                if let Some(device) = self.devices.iter_mut().find(|d| d.id == id) {
                    device.raw = Some(controls);
                }
            }
            InputEvent::RawButton {
                id,
                code,
                value,
                at,
            } => {
                let Some(device) = self.devices.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                device.rate.record(at);
                let edge = device.raw.as_mut().and_then(|r| r.set_button(code, value));
                if let Some((number, edge)) = edge {
                    let kind = match edge {
                        Edge::Pressed => LogKind::RawPressed(number),
                        Edge::Released => LogKind::RawReleased(number),
                    };
                    self.log.push(LogEntry {
                        at,
                        device: id,
                        kind,
                    });
                }
            }
            InputEvent::RawAxis {
                id,
                code,
                value,
                at,
            } => {
                let Some(device) = self.devices.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                device.rate.record(at);
                if let Some(raw) = &mut device.raw {
                    raw.set_axis(code, value);
                }
            }
            InputEvent::Power { id, power } => {
                if let Some(device) = self.devices.iter_mut().find(|d| d.id == id) {
                    device.info.power = power;
                }
            }
        }
    }

    fn select_relative(&mut self, delta: isize) {
        if self.devices.is_empty() {
            return;
        }
        let len = self.devices.len() as isize;
        let current = self
            .selected
            .and_then(|id| self.devices.iter().position(|d| d.id == id))
            .map_or(-1, |i| i as isize);
        let next = if current < 0 {
            0
        } else {
            (current + delta).rem_euclid(len)
        };
        self.selected = Some(self.devices[next as usize].id);
    }

    fn change_settings(&mut self, f: impl FnOnce(&mut Settings)) -> Option<Effect> {
        let before = self.settings.clone();
        f(&mut self.settings);
        (before != self.settings).then_some(Effect::PersistSettings)
    }

    fn change_selected_device(&mut self, f: impl FnOnce(&mut DeviceSettings)) -> Option<Effect> {
        let key = self.selected()?.info.guid.to_hex();
        let mut device_settings = self.settings.device(&key);
        let before = device_settings;
        f(&mut device_settings);
        if device_settings == before {
            return None;
        }
        self.settings.devices.insert(key, device_settings);
        Some(Effect::PersistSettings)
    }
}

fn log_edge(at: Timestamp, device: DeviceId, button: crate::input::Button, edge: Edge) -> LogEntry {
    let kind = match edge {
        Edge::Pressed => LogKind::Pressed(button),
        Edge::Released => LogKind::Released(button),
    };
    LogEntry { at, device, kind }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approx_eq;
    use crate::device::{PowerState, test_info};
    use crate::input::Button;
    use gamepad_theme::ThemeId;

    fn connect(s: &mut AppState, id: u32, name: &str) {
        s.apply(Action::Input(InputEvent::Connected {
            id: DeviceId(id),
            info: test_info(name),
            at: Timestamp(0),
        }));
    }

    fn disconnect(s: &mut AppState, id: u32) {
        s.apply(Action::Input(InputEvent::Disconnected {
            id: DeviceId(id),
            at: Timestamp(1),
        }));
    }

    fn button(id: u32, button: Button, value: f32, at: u64) -> InputEvent {
        InputEvent::Button {
            id: DeviceId(id),
            button,
            value,
            at: Timestamp(at),
        }
    }

    #[test]
    fn first_device_is_auto_selected() {
        // FR-001-01, FR-001-04
        let mut s = AppState::default();
        connect(&mut s, 3, "A");
        assert_eq!(s.selected_id(), Some(DeviceId(3)));
        connect(&mut s, 4, "B");
        assert_eq!(s.selected_id(), Some(DeviceId(3)));
    }

    #[test]
    fn duplicate_connect_updates_instead_of_duplicating() {
        // FR-001-02
        let mut s = AppState::default();
        connect(&mut s, 1, "A");
        s.apply_batch([button(1, Button::South, 1.0, 5)]);
        connect(&mut s, 1, "A renamed");
        assert_eq!(s.devices().len(), 1);
        assert_eq!(s.devices()[0].info.name, "A renamed");
        assert!(s.devices()[0].input.pressed(Button::South), "input kept");
    }

    #[test]
    fn buttons_the_layout_lacks_are_ignored() {
        // FR-008-17: SDL `misc1` may be another button, like Mute on a PS5 pad
        let mut s = AppState::default();
        connect(&mut s, 1, "Xbox");
        let logged = s.log().iter().count();
        s.apply_batch([button(1, Button::Capture, 1.0, 5)]);
        assert!(!s.devices()[0].input.pressed(Button::Capture));
        assert_eq!(s.log().iter().count(), logged);
    }

    #[test]
    fn unrecognised_device_logs_raw_numbers_only() {
        // FR-002-14, FR-002-16
        use crate::raw::RawControl;
        let mut s = AppState::default();
        connect(&mut s, 1, "Wheel");
        let control = |code| RawControl { code, value: 0.0 };
        let raw_button = |code, value| InputEvent::RawButton {
            id: DeviceId(1),
            code,
            value,
            at: Timestamp(5),
        };
        s.apply_batch([
            InputEvent::RawControls {
                id: DeviceId(1),
                controls: RawControls::new(vec![control(0)], vec![control(10), control(11)]),
            },
            raw_button(11, 1.0),
            button(1, Button::East, 1.0, 5),
            InputEvent::RawAxis {
                id: DeviceId(1),
                code: 0,
                value: -0.5,
                at: Timestamp(6),
            },
            raw_button(11, 0.0),
            button(1, Button::East, 0.0, 7),
        ]);
        let kinds: Vec<_> = s.log().iter().map(|e| e.kind.clone()).collect();
        assert_eq!(
            kinds,
            [
                LogKind::RawReleased(2),
                LogKind::RawPressed(2),
                LogKind::Connected("Wheel".into())
            ]
        );
        let raw = s.devices()[0].raw.as_ref().unwrap();
        assert!(approx_eq(raw.axes()[0].value, -0.5));
    }

    #[test]
    fn devices_keep_connection_order() {
        // FR-001-03
        let mut s = AppState::default();
        for (id, name) in [(9, "C"), (2, "A"), (5, "B")] {
            connect(&mut s, id, name);
        }
        let ids: Vec<u32> = s.devices().iter().map(|d| d.id.0).collect();
        assert_eq!(ids, [9, 2, 5]);
    }

    #[test]
    fn removing_unselected_keeps_selection() {
        // FR-001-05
        let mut s = AppState::default();
        connect(&mut s, 1, "A");
        connect(&mut s, 2, "B");
        s.apply(Action::SelectDevice(DeviceId(2)));
        disconnect(&mut s, 1);
        assert_eq!(s.selected_id(), Some(DeviceId(2)));
        assert_eq!(s.devices().len(), 1);
    }

    #[test]
    fn removing_selected_moves_to_next_then_previous_then_none() {
        // FR-001-05
        let mut s = AppState::default();
        for id in 1..=3 {
            connect(&mut s, id, "X");
        }
        s.apply(Action::SelectDevice(DeviceId(2)));
        disconnect(&mut s, 2);
        assert_eq!(s.selected_id(), Some(DeviceId(3)), "next");
        disconnect(&mut s, 3);
        assert_eq!(s.selected_id(), Some(DeviceId(1)), "previous");
        disconnect(&mut s, 1);
        assert_eq!(s.selected_id(), None);
    }

    #[test]
    fn select_next_and_previous_wrap() {
        // FR-001-06
        let mut s = AppState::default();
        for id in 1..=3 {
            connect(&mut s, id, "X");
        }
        s.apply(Action::SelectPrevious);
        assert_eq!(s.selected_id(), Some(DeviceId(3)));
        s.apply(Action::SelectNext);
        assert_eq!(s.selected_id(), Some(DeviceId(1)));
        s.apply(Action::SelectDevice(DeviceId(99)));
        assert_eq!(s.selected_id(), Some(DeviceId(1)), "unknown id ignored");
    }

    #[test]
    fn batch_of_fast_taps_never_sticks() {
        // FR-002-03, FR-002-04 (BUG-05)
        let mut s = AppState::default();
        connect(&mut s, 1, "A");
        let events = (0..10_000u64).flat_map(|i| {
            [
                button(1, Button::East, 1.0, i * 2),
                button(1, Button::East, 0.0, i * 2 + 1),
            ]
        });
        s.apply_batch(events);
        assert!(!s.devices()[0].input.pressed(Button::East));
    }

    #[test]
    fn events_for_unknown_devices_are_ignored() {
        // FR-002-10
        let mut s = AppState::default();
        s.apply_batch([button(42, Button::South, 1.0, 0)]);
        assert!(s.devices().is_empty());
        assert!(s.log().is_empty());
    }

    #[test]
    fn log_records_edges_and_connections_only() {
        // FR-002-12
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply_batch([
            button(1, Button::South, 1.0, 1),
            button(1, Button::South, 1.0, 2),
            InputEvent::Axis {
                id: DeviceId(1),
                axis: Axis::LeftStickX,
                value: 0.7,
                at: Timestamp(3),
            },
            button(1, Button::South, 0.0, 4),
        ]);
        let kinds: Vec<&LogKind> = s.log().iter().map(|e| &e.kind).collect();
        assert_eq!(
            kinds,
            [
                &LogKind::Released(Button::South),
                &LogKind::Pressed(Button::South),
                &LogKind::Connected("Pad".into())
            ]
        );
    }

    #[test]
    fn trigger_axis_edge_is_logged_as_trigger() {
        // FR-002-12, FR-002-06
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply_batch([InputEvent::Axis {
            id: DeviceId(1),
            axis: Axis::RightTriggerAxis,
            value: 1.0,
            at: Timestamp(2),
        }]);
        assert_eq!(
            s.log().iter().next().map(|e| &e.kind),
            Some(&LogKind::Pressed(Button::RightTrigger))
        );
    }

    #[test]
    fn stick_motion_feeds_circularity_and_rate() {
        // FR-004-05, FR-002-11
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply_batch([InputEvent::Axis {
            id: DeviceId(1),
            axis: Axis::RightStickX,
            value: 1.0,
            at: Timestamp(10),
        }]);
        assert!(s.devices()[0].circularity[Side::Right.index()].coverage() > 0.0);
    }

    #[test]
    fn power_updates_info() {
        // FR-001-07
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply(Action::Input(InputEvent::Power {
            id: DeviceId(1),
            power: PowerState::Charging(40),
        }));
        assert_eq!(s.devices()[0].info.power, PowerState::Charging(40));
    }

    #[test]
    fn theme_and_language_changes_persist_once() {
        // FR-007-07
        let mut s = AppState::default();
        let pref = ThemePreference::Fixed(ThemeId::Catppuccin);
        assert_eq!(
            s.apply(Action::SetTheme(pref)),
            Some(Effect::PersistSettings)
        );
        assert_eq!(s.apply(Action::SetTheme(pref)), None, "no-op change");
        assert_eq!(s.settings().theme, pref);
    }

    #[test]
    fn deadzone_is_stored_per_guid_and_survives_reconnect() {
        // FR-004-09
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        let dz = Deadzone {
            inner: 0.2,
            outer: 0.9,
        };
        let control = DeadzoneControl::Stick(Side::Left);
        assert_eq!(
            s.apply(Action::SetDeadzone(control, dz)),
            Some(Effect::PersistSettings)
        );
        disconnect(&mut s, 1);
        connect(&mut s, 7, "Pad"); // same GUID (test_info derives it from the name)
        let device = s.selected().unwrap();
        assert_eq!(s.device_settings(device).get(control), dz);
    }

    #[test]
    fn deadzone_changes_are_sanitized() {
        // FR-004-03
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        let control = DeadzoneControl::Trigger(Side::Right);
        s.apply(Action::SetDeadzone(
            control,
            Deadzone {
                inner: 0.7,
                outer: 2.0,
            },
        ));
        let d = s.device_settings(s.selected().unwrap()).get(control);
        assert_eq!(
            d,
            Deadzone {
                inner: 0.5,
                outer: 1.0
            }
        );
    }

    #[test]
    fn processed_values_use_device_deadzone() {
        // FR-004-01, FR-004-02
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply_batch([
            InputEvent::Axis {
                id: DeviceId(1),
                axis: Axis::LeftStickX,
                value: 0.04,
                at: Timestamp(1),
            },
            button(1, Button::LeftTrigger, 0.01, 2),
        ]);
        let d = s.selected().unwrap();
        assert_eq!(s.processed_stick(d, Side::Left), Vec2::ZERO);
        assert!(approx_eq(s.processed_trigger(d, Side::Left), 0.0));
    }

    #[test]
    fn suggest_uses_resting_offset() {
        // FR-004-08
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply_batch([InputEvent::Axis {
            id: DeviceId(1),
            axis: Axis::RightStickY,
            value: 0.08,
            at: Timestamp(1),
        }]);
        s.apply(Action::SuggestDeadzone(Side::Right));
        let d = s.device_settings(s.selected().unwrap()).right_stick;
        assert!(approx_eq(d.inner, 0.12));
        assert!(approx_eq(d.outer, 1.0));
    }

    #[test]
    fn reset_restores_defaults() {
        // FR-004-10, FR-004-06
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        let control = DeadzoneControl::Stick(Side::Left);
        s.apply(Action::SetDeadzone(
            control,
            Deadzone {
                inner: 0.3,
                outer: 0.8,
            },
        ));
        s.apply(Action::ResetDeadzone(control));
        assert_eq!(
            s.device_settings(s.selected().unwrap()).get(control),
            Deadzone::STICK_DEFAULT
        );

        s.apply(Action::SetDeadzone(
            control,
            Deadzone {
                inner: 0.3,
                outer: 0.8,
            },
        ));
        s.apply_batch([InputEvent::Axis {
            id: DeviceId(1),
            axis: Axis::LeftStickX,
            value: 1.0,
            at: Timestamp(1),
        }]);
        assert_eq!(s.apply(Action::ResetDevice), Some(Effect::PersistSettings));
        let d = s.selected().unwrap();
        assert_eq!(s.device_settings(d), DeviceSettings::default());
        assert!(approx_eq(d.circularity[0].coverage(), 0.0));
    }

    #[test]
    fn reset_circularity_clears_one_stick() {
        // FR-004-06
        let mut s = AppState::default();
        connect(&mut s, 1, "Pad");
        s.apply_batch([
            InputEvent::Axis {
                id: DeviceId(1),
                axis: Axis::LeftStickX,
                value: 1.0,
                at: Timestamp(1),
            },
            InputEvent::Axis {
                id: DeviceId(1),
                axis: Axis::RightStickX,
                value: 1.0,
                at: Timestamp(2),
            },
        ]);
        s.apply(Action::ResetCircularity(Side::Left));
        let d = s.selected().unwrap();
        assert!(approx_eq(d.circularity[0].coverage(), 0.0));
        assert!(d.circularity[1].coverage() > 0.0);
    }

    #[test]
    fn rumble_only_when_supported() {
        // FR-009-03
        let mut s = AppState::default();
        assert_eq!(s.apply(Action::TestRumble), None, "no device");
        connect(&mut s, 1, "Pad");
        s.apply(Action::SetRumble(RumbleConfig {
            strong: 2.0,
            weak: 0.5,
            duration_ms: 250,
        }));
        assert_eq!(
            s.apply(Action::TestRumble),
            Some(Effect::Rumble {
                id: DeviceId(1),
                strong: 1.0,
                weak: 0.5,
                duration_ms: 250
            })
        );
        let mut info = test_info("Pad");
        info.ff_supported = false;
        s.apply(Action::Input(InputEvent::Connected {
            id: DeviceId(1),
            info,
            at: Timestamp(0),
        }));
        assert_eq!(s.apply(Action::TestRumble), None);
    }

    #[test]
    fn rumble_magnitude_maps_to_u16() {
        // FR-009-04
        assert_eq!(RumbleConfig::to_u16(0.0), 0);
        assert_eq!(RumbleConfig::to_u16(1.0), u16::MAX);
        assert_eq!(RumbleConfig::to_u16(0.5), 32768);
        assert_eq!(RumbleConfig::to_u16(-1.0), 0);
    }

    #[test]
    fn settings_view_open_close() {
        // FR-007-06
        let mut s = AppState::default();
        s.apply(Action::OpenSettings);
        assert!(s.settings_open());
        s.apply(Action::SetTab(Tab::Diagnostics));
        assert!(!s.settings_open(), "choosing a tab leaves settings");
        assert_eq!(s.tab(), Tab::Diagnostics);
        s.apply(Action::OpenSettings);
        s.apply(Action::CloseSettings);
        assert!(!s.settings_open());
    }

    #[test]
    fn selecting_a_device_leaves_settings_and_keeps_tab() {
        // FR-001-06, FR-007-06
        let mut s = AppState::default();
        connect(&mut s, 1, "A");
        s.apply(Action::SetTab(Tab::Diagnostics));
        s.apply(Action::OpenSettings);
        s.apply(Action::SelectDevice(DeviceId(1)));
        assert!(!s.settings_open());
        assert_eq!(s.tab(), Tab::Diagnostics);
    }
}
