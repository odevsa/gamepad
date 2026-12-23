# Architecture Overview

Gamepad is a desktop gamepad/joystick tester written in Rust with a
[gpui](https://gpui.rs) user interface. The code follows **Clean Architecture**:
pure policy in the centre, I/O and frameworks at the edges, and dependencies that
only point inwards.

## 1. Workspace layout

```
gamepad/                      # workspace root + the `gamepad` binary crate
├── src/                      # presentation layer + composition root (gpui views)
│   ├── main.rs               # boots gpui, wires adapters, opens the window
│   ├── app/                  # AppModel entity, actions, keybindings, effect runner
│   └── views/                # screens: shell, sidebar, tester, diagnostics, settings
│       └── controller/       # line-art controller drawing (geometry is pure + tested)
├── crates/
│   ├── gamepad-core/         # domain + application (pure, no I/O, no gpui)
│   ├── gamepad-i18n/         # Language, TextKey, locales (pure)
│   ├── gamepad-theme/        # ThemeId, palettes, design tokens (pure)
│   ├── gamepad-infra/        # adapters: gilrs backend, settings file, OS locale, layout DB
│   └── gamepad-ui/           # reusable gpui component library + theme bridge + icons
├── data/                     # embedded data files (layouts.json)
├── assets/                   # icons (SVG) and app icon
├── docs/                     # specs, ADRs, conventions  ← start here
└── packaging/                # linux / macos / windows packaging (pattern from ../mesh)
```

## 2. Layers and the dependency rule

```
                ┌──────────────────────────────┐
                │  gamepad (bin) – presentation│  gpui views, composition root
                └──────┬─────────┬─────────┬───┘
                       │         │         │
              ┌────────▼──┐ ┌────▼─────┐ ┌─▼────────────┐
              │gamepad-ui │ │gamepad-  │ │gamepad-infra │  frameworks & drivers
              │(gpui)     │ │core      │◄┤(gilrs, fs)   │
              └────┬──────┘ └──┬───┬───┘ └──────────────┘
                   │           │   │
              ┌────▼───────────▼┐ ┌▼─────────────┐
              │ gamepad-theme   │ │ gamepad-i18n │  pure leaf crates
              └─────────────────┘ └──────────────┘
```

| Crate | May depend on | Must NOT depend on |
|-------|---------------|--------------------|
| `gamepad-i18n` | `serde` | anything else in the workspace, gpui, I/O |
| `gamepad-theme` | `serde` | gpui, I/O, other workspace crates |
| `gamepad-core` | `gamepad-i18n`, `gamepad-theme` (identifier types only), `serde` | gpui, gilrs, filesystem, threads, clocks |
| `gamepad-infra` | `gamepad-core`, gilrs, directories, sys-locale, serde_json | gpui, `gamepad-ui` |
| `gamepad-ui` | `gamepad-theme`, gpui | `gamepad-core`, `gamepad-infra` (components are domain-agnostic) |
| `gamepad` (bin) | everything | — |

The rule is enforced by `scripts/check-architecture.sh` (run by `just lint`, CI and
the Claude Code stop hook).

## 3. Runtime data flow

```
 OS HID ──► gilrs ──► [infra] input thread ──► InputEvent (channel, unbounded)
                       (blocking read,                 │
                        gilrs filters off,             ▼
                        own Button/Axis types)  [bin] AppModel task: drain ALL
                                                 pending events, reduce each into
                                                 core::AppState, cx.notify() ONCE
                                                       │
                       ┌───────────────────────────────┤ Effects returned by reduce()
                       ▼                               ▼
         [infra] SettingsRepository.save    [infra] BackendHandle.rumble(...)
```

1. **Infra** owns the only gilrs instance on a dedicated thread. It blocks on
   `next_event_blocking`, converts gilrs types to core types and sends
   `core::InputEvent`s through an unbounded channel. Nothing is ever dropped (BUG-05).
2. **Presentation** (`AppModel`, a gpui entity) awaits the channel, drains every
   queued event, feeds each into `AppState::apply`, and calls `cx.notify()` once per
   batch: at most one re-render per frame, regardless of event rate (BUG-06).
3. **Core** (`AppState`) is a pure state machine. `apply(Action) -> Effects`
   mutates state and returns side effects as data (persist settings, rumble).
4. The bin's **effect runner** executes effects through ports implemented in infra.

## 4. Single sources of truth

| Concern | The one place it lives | Everything else… |
|---------|------------------------|------------------|
| Live input, devices, selection, diagnostics | `gamepad_core::AppState` inside the `AppModel` entity | reads it through `&AppState`; never caches copies |
| User settings (theme, language, deadzones) | `AppState::settings` | persisted by infra, never read from disk elsewhere |
| Effective theme / language | derived on demand: `resolve(preference, system)` | never stored |
| Colours and design tokens | `gamepad-theme` palettes | views use semantic tokens (`theme.accent`), never `rgb(..)` |
| User-visible text | `gamepad-i18n` `TextKey` + locale files | views call `t(TextKey::X)`, never string literals |
| Controller visuals per layout | `src/views/controller/geometry.rs` | painter only draws what geometry describes |
| Layout detection rules | `data/layouts.json` (+ user override file) | no vendor IDs hard-coded in Rust |
| Input remapping | `data/sdl/` + `data/gamecontrollerdb_extra.txt` (+ user `gamecontrollerdb.txt`), applied by gilrs | no per-device remapping code |
| Raw controls of unrecognised devices | `gamepad_core::raw::RawControls` in `AppState` | infra declares and updates them through `InputEvent`s |
| Version | `[workspace.package] version` in `Cargo.toml` | packaging reads it; `just version X.Y.Z` |
| Button/axis naming per layout | `gamepad_core::layout::LayoutKind` label table | views never branch on vendor |

## 5. Performance budget (NFR-PERF)

* Input-to-pixel latency ≤ 1 frame after the OS delivers the event.
* Idle CPU ≈ 0 %: the input thread blocks; no polling loops; no timers when idle.
* No allocation per input event in the hot path (`InputState` uses fixed arrays
  indexed by enum, not hash maps).
* Exactly one `cx.notify()` per drained batch.
* Controller geometry is built once per layout and cached; painting only
  transforms and fills paths.

## 6. Testing strategy

* `gamepad-core`, `gamepad-i18n`, `gamepad-theme`: exhaustive unit tests (pure).
* `gamepad-infra`: unit tests for conversions, parsing and the settings file
  (temp dirs); the gilrs thread is behind the `InputBackend` port and is not
  unit-tested.
* `gamepad-ui` and views: pure parts (geometry, colour conversion, formatting)
  are unit-tested; gpui rendering is verified manually via the `run` checklist.
* See [conventions/testing.md](../conventions/testing.md).
