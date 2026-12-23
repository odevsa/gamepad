# ADR-0011: Temporary workaround for controllers that become accessible late

**Status:** Accepted (2026-12-23), **temporary**: remove it when gilrs is fixed

## Context
On Linux, `joycond` makes a Joy-Con inaccessible when it connects and grants access once
the user chooses how to use it, announced by a udev `change` event. gilrs-core 0.6.8
(and its main branch on 2026-12-23) only handles `add` and `remove`, in `handle_hotplug`
of `src/platform/linux/gamepad.rs`: opening the device fails on `add` and is never tried
again. The Joy-Con appeared only after reopening the app (FR-001-13).

## Decision
* `gamepad-infra::late_access` watches permission changes in `/dev/input` with inotify.
  Its thread sleeps until the kernel wakes it; pressing buttons does not.
* When a changed node is a controller gilrs does not have, the backend starts gilrs
  again, once. Ordinary controllers are already open by then, so nothing happens.
* Controllers keep their `DeviceId` across the restart, matched by device node.
* Everything belonging to this is marked `WORKAROUND(gilrs-hotplug)`.

Rejected:
* **Patched copy of gilrs-core**: worked, but the product owner does not want modified
  libraries.
* **Polling `/dev/input`**: wakes the app for nothing (NFR-PERF-02).
* **gilrs' inotify mode** (`GILRS_DISABLE_UDEV`): loses udev's joystick classification,
  so touchpads could be listed as controllers.

## Consequences
* An input that changes during the restart can be lost.
* gilrs' old hot-plug thread ends at the next hot-plug event, not at once.
* `inotify` becomes a direct dependency on Linux; gilrs already brought it in.

## How to remove it
When a gilrs release also tries to open devices on udev `change`:
1. Update gilrs. Delete `late_access.rs` and its `mod` line.
2. `grep -rn "WORKAROUND(gilrs-hotplug)" crates Cargo.toml` and delete what it marks: the
   check in the loop and `restart_gilrs` in `backend.rs`, and the `inotify` dependency
   (also in `crates/gamepad-infra/Cargo.toml`).
3. In `backend.rs`, drop `Watcher` and `device_ids`; the id is the gilrs number again:
   `DeviceId(u32::try_from(usize::from(gid)).unwrap_or(u32::MAX))`.
4. Keep FR-001-13, change its verification to *manual* and check it with a Joy-Con and
   `joycond` (skill `run-app`). Mark this ADR as superseded.
