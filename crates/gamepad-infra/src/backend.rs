//! The gilrs input thread (spec 002, ADR-0007).
//!
//! Owns the only `Gilrs` instance. Blocks on input (FR-002-02), converts to core
//! events, and sends them through an unbounded channel (FR-002-03). Rumble
//! commands come back through a second channel (spec 009).

use crate::late_access::{self, DeviceIds, Watcher};
use crate::{convert, mappings, raw, rumble};
use gamepad_core::layout::{DeviceIdentity, LayoutRules};
use gamepad_core::state::RumbleConfig;
use gamepad_core::{DeviceId, DeviceInfo, Guid, InputEvent, PowerState, Timestamp};
use gilrs::{EventType, Gamepad, GamepadId, Gilrs, GilrsBuilder, MappingSource};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant, UNIX_EPOCH};

/// How long the thread may block before servicing commands (rumble latency bound).
const COMMAND_LATENCY: Duration = Duration::from_millis(50);
/// How often power info is refreshed (FR-001-09).
const POWER_REFRESH: Duration = Duration::from_secs(30);

/// Inputs to the backend thread.
#[derive(Debug, Clone, Default)]
pub struct BackendConfig {
    /// Extra SDL GameControllerDB lines from the user (FR-008-10).
    pub user_sdl_mappings: Option<String>,
    /// User layout rules, checked before the embedded ones (FR-008-04).
    pub user_layouts: Option<LayoutRules>,
}

#[derive(Debug, Clone, Copy)]
enum Command {
    Rumble {
        id: DeviceId,
        strong: f32,
        weak: f32,
        duration_ms: u32,
    },
}

/// Handle used by the app to send commands to the backend thread. Cheap to clone.
#[derive(Debug, Clone)]
pub struct BackendHandle {
    commands: flume::Sender<Command>,
}

impl BackendHandle {
    /// Plays a rumble effect, replacing any running one on that device (FR-009-03, FR-009-05).
    pub fn rumble(&self, id: DeviceId, strong: f32, weak: f32, duration_ms: u32) {
        if self
            .commands
            .send(Command::Rumble {
                id,
                strong,
                weak,
                duration_ms,
            })
            .is_err()
        {
            log::warn!("input backend is not running; rumble ignored");
        }
    }
}

/// Starts the input thread. Returns the command handle and the event receiver.
pub fn spawn_backend(config: BackendConfig) -> (BackendHandle, flume::Receiver<InputEvent>) {
    let (event_tx, event_rx) = flume::unbounded();
    let (command_tx, command_rx) = flume::unbounded();
    let spawned = std::thread::Builder::new()
        .name("gamepad-input".into())
        .spawn(move || run(config, &event_tx, &command_rx));
    if let Err(e) = spawned {
        log::error!("cannot start input thread: {e}");
    }
    (
        BackendHandle {
            commands: command_tx,
        },
        event_rx,
    )
}

fn build_gilrs(config: &BackendConfig) -> Option<Gilrs> {
    let builder = GilrsBuilder::new()
        .with_default_filters(false) // FR-002-13: raw values (BUG-18)
        .with_force_feedback(rumble::USES_GILRS) // FR-009-06
        .add_included_mappings(false) // FR-008-10: it would override user lines
        .add_env_mappings(true)
        .add_mappings(&mappings::sdl_mappings(config.user_sdl_mappings.as_deref()));
    match builder.build() {
        Ok(g) => Some(g),
        Err(gilrs::Error::NotImplemented(g)) => {
            log::warn!("gamepad input is not supported on this platform");
            Some(g)
        }
        Err(e) => {
            log::error!("cannot initialise gamepad input: {e}");
            None
        }
    }
}

struct Backend {
    gilrs: Gilrs,
    embedded_layouts: LayoutRules,
    user_layouts: Option<LayoutRules>,
    device_ids: DeviceIds<GamepadId>,
    ids: HashMap<DeviceId, GamepadId>,
    rumbles: HashMap<DeviceId, (rumble::Playing, Instant)>,
    powers: HashMap<DeviceId, PowerState>,
    /// Devices that also report raw controls (FR-008-12).
    unrecognised: HashSet<DeviceId>,
}

fn run(
    config: BackendConfig,
    events: &flume::Sender<InputEvent>,
    commands: &flume::Receiver<Command>,
) {
    let watcher = Watcher::spawn(); // before gilrs, so that no change is lost
    let Some(gilrs) = build_gilrs(&config) else {
        return;
    };
    let mut backend = Backend {
        gilrs,
        embedded_layouts: LayoutRules::embedded(),
        user_layouts: config.user_layouts.clone(),
        device_ids: DeviceIds::new(),
        ids: HashMap::new(),
        rumbles: HashMap::new(),
        powers: HashMap::new(),
        unrecognised: HashSet::new(),
    };

    // FR-001-01: devices already connected.
    let initial: Vec<GamepadId> = backend.gilrs.gamepads().map(|(id, _)| id).collect();
    for gid in initial {
        for event in backend.connected(gid, now()) {
            if events.send(event).is_err() {
                return;
            }
        }
    }

    let mut last_power = Instant::now();
    loop {
        for command in commands.try_iter() {
            backend.handle(command);
        }
        let now_instant = Instant::now();
        backend.rumbles.retain(|_, (_, until)| *until > now_instant);
        if last_power.elapsed() >= POWER_REFRESH {
            last_power = Instant::now();
            for event in backend.power_changes() {
                if events.send(event).is_err() {
                    return;
                }
            }
        }

        // WORKAROUND(gilrs-hotplug), ADR-0011.
        if watcher.missed_by(&backend.gilrs) {
            for event in backend.restart_gilrs(&config) {
                if events.send(event).is_err() {
                    return;
                }
            }
        }

        let Some(ev) = backend.gilrs.next_event_blocking(Some(COMMAND_LATENCY)) else {
            if events.is_disconnected() {
                return;
            }
            continue;
        };
        let at = timestamp(ev.time);
        let id = backend.device_ids.get(ev.id);
        if backend.unrecognised.contains(&id)
            && let Some(event) = raw::event(&backend.gilrs.gamepad(ev.id), id, ev.event, at)
            && events.send(event).is_err()
        {
            return; // UI is gone
        }
        let event = match ev.event {
            EventType::Connected => {
                for event in backend.connected(ev.id, at) {
                    if events.send(event).is_err() {
                        return; // UI is gone
                    }
                }
                None
            }
            EventType::Disconnected => {
                backend.forget(id);
                Some(InputEvent::Disconnected { id, at })
            }
            EventType::ButtonChanged(button, value, _) => {
                convert::button(button).map(|button| InputEvent::Button {
                    id,
                    button,
                    value,
                    at,
                })
            }
            EventType::AxisChanged(axis, value, _) => {
                if let Some(buttons) = convert::dpad(axis, value) {
                    for (button, value) in buttons {
                        let event = InputEvent::Button {
                            id,
                            button,
                            value,
                            at,
                        };
                        if events.send(event).is_err() {
                            return; // UI is gone
                        }
                    }
                }
                convert::axis(axis).map(|axis| InputEvent::Axis {
                    id,
                    axis,
                    value,
                    at,
                })
            }
            _ => None,
        };
        if let Some(event) = event
            && events.send(event).is_err()
        {
            return; // UI is gone
        }
    }
}

impl Backend {
    /// `Connected`, then the raw controls if the device is unrecognised.
    fn connected(
        &mut self,
        gid: GamepadId,
        at: Timestamp,
    ) -> impl Iterator<Item = InputEvent> + use<> {
        let id = self.device_ids.get(gid);
        self.ids.insert(id, gid);
        let gamepad = self.gilrs.gamepad(gid);
        let info = self.info(&gamepad);
        self.powers.insert(id, info.power);
        let mapped = gamepad.mapping_source() == MappingSource::SdlMappings;
        let controls = raw::is_unrecognised(info.layout, mapped, info.guid).then(|| {
            self.unrecognised.insert(id);
            InputEvent::RawControls {
                id,
                controls: raw::controls(&gamepad),
            }
        });
        std::iter::once(InputEvent::Connected { id, info, at }).chain(controls)
    }

    /// WORKAROUND(gilrs-hotplug), ADR-0011: starts gilrs again to find a controller it
    /// missed. The others keep their ids, so they stay in the list and selected.
    fn restart_gilrs(&mut self, config: &BackendConfig) -> Vec<InputEvent> {
        let started = Instant::now();
        let Some(gilrs) = build_gilrs(config) else {
            return Vec::new();
        };
        let old: HashMap<_, _> = self
            .ids
            .iter()
            .filter_map(|(id, gid)| Some((late_access::node(&self.gilrs.gamepad(*gid))?, *id)))
            .collect();
        let kept: Vec<(GamepadId, DeviceId)> = gilrs
            .gamepads()
            .filter_map(|(gid, gp)| Some((gid, *old.get(&late_access::node(&gp)?)?)))
            .collect();
        self.gilrs = gilrs;
        self.device_ids.restart(kept.iter().copied());

        let mut gone: Vec<DeviceId> = self.ids.keys().copied().collect();
        gone.retain(|id| !kept.iter().any(|(_, k)| k == id));
        let mut out = Vec::new();
        for id in gone {
            self.forget(id);
            out.push(InputEvent::Disconnected { id, at: now() });
        }
        let found: Vec<GamepadId> = self.gilrs.gamepads().map(|(gid, _)| gid).collect();
        for gid in found {
            out.extend(self.connected(gid, now()));
        }
        log::info!(
            "a controller became accessible: gilrs restarted in {:?}",
            started.elapsed()
        );
        out
    }

    fn forget(&mut self, id: DeviceId) {
        self.ids.remove(&id);
        self.rumbles.remove(&id);
        self.powers.remove(&id);
        self.unrecognised.remove(&id);
    }

    fn info(&self, gp: &Gamepad<'_>) -> DeviceInfo {
        let name = gp.name().trim().to_owned();
        let identity = DeviceIdentity {
            vendor_id: gp.vendor_id(),
            product_id: gp.product_id(),
            name: &name,
        };
        let layout = self
            .embedded_layouts
            .resolve(self.user_layouts.as_ref(), &identity);
        let guid = Guid(gp.uuid());
        let bus = convert::bus(guid);
        DeviceInfo {
            vendor_id: gp.vendor_id(),
            product_id: gp.product_id(),
            guid,
            layout,
            bus,
            power: convert::power(gp.power_info(), bus),
            ff_supported: gp.is_ff_supported(),
            name,
        }
    }

    fn power_changes(&mut self) -> Vec<InputEvent> {
        let mut out = Vec::new();
        for (id, gid) in &self.ids {
            let Some(gp) = self.gilrs.connected_gamepad(*gid) else {
                continue;
            };
            let power = convert::power(gp.power_info(), convert::bus(Guid(gp.uuid())));
            if self.powers.insert(*id, power) != Some(power) {
                out.push(InputEvent::Power { id: *id, power });
            }
        }
        out
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Rumble {
                id,
                strong,
                weak,
                duration_ms,
            } => {
                let Some(gid) = self.ids.get(&id).copied() else {
                    return;
                };
                // Dropping the previous effect stops it (FR-009-05).
                self.rumbles.remove(&id);
                let request = rumble::Request {
                    strong: RumbleConfig::to_u16(strong),
                    weak: RumbleConfig::to_u16(weak),
                    duration_ms,
                };
                match rumble::play(&mut self.gilrs, gid, request) {
                    Ok(playing) => {
                        let until = Instant::now() + Duration::from_millis(u64::from(duration_ms));
                        self.rumbles.insert(id, (playing, until));
                    }
                    Err(e) => log::warn!("rumble failed: {e}"),
                }
            }
        }
    }
}

fn timestamp(time: std::time::SystemTime) -> Timestamp {
    Timestamp(
        time.duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_micros() as u64),
    )
}

fn now() -> Timestamp {
    timestamp(std::time::SystemTime::now())
}
