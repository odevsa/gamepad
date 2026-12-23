//! WORKAROUND(gilrs-hotplug): controllers that become accessible late (FR-001-13).
//!
//! **Temporary; delete it once gilrs handles udev `change` events.** ADR-0011 has the
//! reasons and the removal steps.
//!
//! On Linux, `joycond` keeps a Joy-Con closed to other programs until the user chooses
//! how to use it. gilrs tries to open a device only when it is added, so it misses the
//! Joy-Con. A thread sleeps on inotify until permissions change in `/dev/input`; when
//! that reveals a controller gilrs does not have, the backend starts gilrs again.

pub(crate) use platform::{Watcher, node};

use gamepad_core::DeviceId;
use std::collections::HashMap;
use std::hash::Hash;

/// Gives each gilrs gamepad (`K`) the id the app knows it by. gilrs numbers gamepads
/// from zero each time it starts; the ids given here survive a restart.
#[derive(Debug)]
pub(crate) struct DeviceIds<K> {
    ids: HashMap<K, DeviceId>,
    next: u32,
}

impl<K: Eq + Hash> DeviceIds<K> {
    pub(crate) fn new() -> Self {
        Self {
            ids: HashMap::new(),
            next: 0,
        }
    }

    /// The id of `gamepad`; a new one the first time.
    pub(crate) fn get(&mut self, gamepad: K) -> DeviceId {
        *self.ids.entry(gamepad).or_insert_with(|| {
            let id = DeviceId(self.next);
            self.next += 1;
            id
        })
    }

    /// Forgets the gamepads of the previous gilrs, except for the ids in `kept`.
    pub(crate) fn restart(&mut self, kept: impl IntoIterator<Item = (K, DeviceId)>) {
        self.ids = kept.into_iter().collect();
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use evdev::{Device, KeyCode};
    use gilrs::{Gamepad, Gilrs, LinuxGamepadExt};
    use inotify::{Inotify, WatchMask};
    use std::collections::BTreeSet;
    use std::fs::OpenOptions;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    const INPUT_DIR: &str = "/dev/input";
    /// Wait after a change: udev sets permissions in steps, and gilrs needs a moment to
    /// open an ordinary controller by itself.
    const SETTLE: Duration = Duration::from_millis(500);

    /// The device node of `gamepad`.
    pub(crate) fn node(gamepad: &Gamepad<'_>) -> Option<PathBuf> {
        Some(gamepad.devpath().to_owned())
    }

    /// Reports controllers whose permissions changed.
    pub(crate) struct Watcher {
        accessible: Option<flume::Receiver<Vec<PathBuf>>>,
    }

    impl Watcher {
        /// Starts watching. On failure late controllers are missed, nothing else.
        pub(crate) fn spawn() -> Self {
            let accessible = watch(Path::new(INPUT_DIR), SETTLE, is_accessible_gamepad)
                .inspect_err(|e| log::warn!("cannot watch {INPUT_DIR}: {e}"))
                .ok();
            Self { accessible }
        }

        /// Whether a controller became accessible that `gilrs` does not have.
        pub(crate) fn missed_by(&self, gilrs: &Gilrs) -> bool {
            let mut changed = self
                .accessible
                .iter()
                .flat_map(|rx| rx.try_iter())
                .flatten();
            changed.any(|path| !gilrs.gamepads().any(|(_, g)| g.devpath() == path))
        }
    }

    /// Watches the `event*` nodes of `dir` from a thread that sleeps until something
    /// changes. Sends the changed nodes that pass `accept`, once they are quiet.
    pub(super) fn watch(
        dir: &Path,
        settle: Duration,
        accept: fn(&Path) -> bool,
    ) -> io::Result<flume::Receiver<Vec<PathBuf>>> {
        let mut inotify = Inotify::init()?;
        inotify.watches().add(dir, WatchMask::ATTRIB)?;
        let (tx, rx) = flume::unbounded();
        let dir = dir.to_owned();
        std::thread::Builder::new()
            .name("gamepad-access".into())
            .spawn(move || {
                loop {
                    let changed = match next_changes(&mut inotify, settle) {
                        Ok(names) => names,
                        Err(e) => {
                            log::warn!("stopped watching {}: {e}", dir.display());
                            return;
                        }
                    };
                    let nodes: Vec<PathBuf> = changed
                        .iter()
                        .map(|name| dir.join(name))
                        .filter(|path| accept(path))
                        .collect();
                    if !nodes.is_empty() && tx.send(nodes).is_err() {
                        return; // the backend is gone
                    }
                }
            })?;
        Ok(rx)
    }

    /// Blocks until nodes change, then collects names until `settle` passes in silence.
    fn next_changes(inotify: &mut Inotify, settle: Duration) -> io::Result<BTreeSet<String>> {
        let mut buffer = [0; 4096];
        let mut names = BTreeSet::new();
        let mut keep = |events: inotify::Events<'_>| {
            let before = names.len();
            let nodes = events
                .filter_map(|e| e.name?.to_str().map(str::to_owned))
                .filter(|name| name.starts_with("event"));
            names.extend(nodes);
            names.len() > before
        };
        keep(inotify.read_events_blocking(&mut buffer)?);
        loop {
            std::thread::sleep(settle);
            match inotify.read_events(&mut buffer) {
                Ok(events) => keep(events),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(names),
                Err(e) => return Err(e),
            };
        }
    }

    /// Whether gilrs could use this node: it opens for reading and writing, and has a
    /// joystick or gamepad button and two axes.
    fn is_accessible_gamepad(path: &Path) -> bool {
        if OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .is_err()
        {
            return false;
        }
        let Ok(device) = Device::open(path) else {
            return false;
        };
        let buttons = KeyCode::BTN_TRIGGER.code()..KeyCode::BTN_TOOL_PEN.code();
        device
            .supported_keys()
            .is_some_and(|keys| keys.iter().any(|k| buttons.contains(&k.code())))
            && device
                .supported_absolute_axes()
                .is_some_and(|axes| axes.iter().count() >= 2)
    }
}

/// gilrs only misses late controllers on Linux.
#[cfg(not(target_os = "linux"))]
mod platform {
    use gilrs::{Gamepad, Gilrs};
    use std::path::PathBuf;

    pub(crate) fn node(_: &Gamepad<'_>) -> Option<PathBuf> {
        None
    }

    pub(crate) struct Watcher;

    impl Watcher {
        pub(crate) fn spawn() -> Self {
            Self
        }

        pub(crate) fn missed_by(&self, _: &Gilrs) -> bool {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_ids_survive_a_restart() {
        // FR-001-13
        let mut ids = DeviceIds::new();
        assert_eq!([ids.get(0), ids.get(1)], [DeviceId(0), DeviceId(1)]);
        assert_eq!(
            ids.get(0),
            DeviceId(0),
            "a reconnected gamepad keeps its id"
        );
        // After the restart gilrs numbers the late controller 0 and the known one 1.
        ids.restart([(1, DeviceId(1))]);
        assert_eq!(ids.get(1), DeviceId(1));
        assert_eq!(ids.get(0), DeviceId(2), "ids are never reused");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_accessible_event_nodes_are_reported() {
        // FR-001-13
        use std::fs::{File, Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;
        use std::time::Duration;

        let dir = tempfile::tempdir().unwrap();
        let [late, closed, other] = ["event7", "event8", "js0"].map(|n| dir.path().join(n));
        for path in [&late, &closed, &other] {
            File::create(path).unwrap();
        }
        let settle = Duration::from_millis(50);
        let accept = |p: &std::path::Path| !p.ends_with("event8");
        let changes = platform::watch(dir.path(), settle, accept).unwrap();
        assert!(changes.recv_timeout(settle * 3).is_err(), "nothing changed");

        for path in [&closed, &other, &late, &late] {
            set_permissions(path, Permissions::from_mode(0o666)).unwrap();
        }
        let seen = changes.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(seen, [late], "one report for the whole burst");
        assert!(changes.recv_timeout(settle * 3).is_err());
    }
}
