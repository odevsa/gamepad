<div align="center">

<img src="assets/gamepad.svg" alt="Gamepad logo" width="100" />

**Gamepad**

**A fast, modern gamepad and joystick tester written in Rust.**

[![Release](https://img.shields.io/github/v/release/odevsa/gamepad?label=Release&style=flat-square&color=blue&logo=github)](https://github.com/odevsa/gamepad/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2024%20Edition-blue?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Build Linux](https://img.shields.io/github/actions/workflow/status/odevsa/gamepad/release-linux.yml?label=Linux&style=flat-square)](https://github.com/odevsa/gamepad/releases/latest)
[![Build Mac](https://img.shields.io/github/actions/workflow/status/odevsa/gamepad/release-macos.yml?label=Mac&style=flat-square)](https://github.com/odevsa/gamepad/releases/latest)
[![Build Windows](https://img.shields.io/github/actions/workflow/status/odevsa/gamepad/release-windows.yml?label=Windows&style=flat-square)](https://github.com/odevsa/gamepad/releases/latest)

[Features](#features) •
[Screenshots](#screenshots) •
[Controllers](#supported-controllers) •
[Installation](#installation) •
[Usage](#usage) •
[Building](#development--building) •
[Contributing](#contributing)

</div>

**Gamepad** is a desktop app for checking that a controller works. Plug it in or pair it over Bluetooth to see every button, stick and trigger respond live, measure stick drift and circularity, and test the vibration motors. It runs on Linux, Windows and macOS, with an interface built on [gpui](https://gpui.rs).

## Features

- **Live Tester**: A drawing of your controller lights up as you use it, next to exact stick and trigger values, button indicators and an event log with timings.
- **Stick & Trigger Diagnostics**:
  - Drift measurement at rest, with a suggested deadzone.
  - Circularity test with the average error.
  - Adjustable deadzones with raw and processed values side by side, saved per controller model.
- **Rumble Test**: Separate strong and weak motor intensity, for 250 ms, 1 s or 3 s, on controllers that support it.
- **Device Info**: Vendor and product ID, wired or wireless connection, battery level and report rate.
- **DIY Controllers**: Unrecognized devices, such as Arduino or ESP32 projects and steering wheels, show every axis and button they declare.
- **Unfiltered Input**: The Tester shows what the controller reports, with no hidden deadzone or smoothing.
- **15 Theme Options**: System (follows light or dark mode live), Light, Dark, Dracula, Catppuccin, Catppuccin Latte, Tokyo Night, One Dark, Nord, Gruvbox, Monokai, Rosé Pine, Everforest, Solarized Dark and Solarized Light.
- **14 Languages**: English, Deutsch, Español, Français, Italiano, 日本語, 한국어, Nederlands, Polski, Português (Brasil), Русский, Türkçe, 简体中文 and 繁體中文. The system language is used by default.

> **Note**: Deadzones are a preview inside the app. They do not change how the controller behaves in games or other apps.

## Screenshots

<div align="center">
  <img src="assets/screenshot-1.png" alt="Home" width="49%" />
  <img src="assets/screenshot-2.png" alt="Setings" width="49%" />
  <br />
  <img src="assets/screenshot-3.png" alt="Tester" width="49%" />
  <img src="assets/screenshot-4.png" alt="Diagnostics" width="49%" />
</div>

## Supported Controllers

The drawing and button labels follow the controller family:

| Family             | Controllers                         | View                                            |
| :----------------- | :---------------------------------- | :---------------------------------------------- |
| **Xbox**           | Xbox One                            | Own drawing, `A` `B` `X` `Y`, `LB` / `RB`       |
| **Xbox Series**    | Xbox Series X, Xbox Series S        | Own drawing, as Xbox One plus `Share`           |
| **Xbox 360**       | Xbox 360                            | Own drawing, `Back` / `Start`                   |
| **PlayStation**    | PlayStation 4                       | DualShock 4 drawing, `✕` `○` `□` `△`            |
| **PlayStation 5**  | DualSense                           | As PlayStation 4, with `Create`                 |
| **PlayStation 3**  | DualShock 3, Sixaxis                | Own drawing, `Select` / `Start`                 |
| **Nintendo**       | Switch Pro Controller               | Own drawing, Nintendo button order, `ZL` / `ZR` |
| **Wii U Pro**      | Wii U Pro Controller                | Own drawing, Nintendo order, `Select` / `Start` |
| **Joy-Con pair**   | Joy-Con (L) and (R) combined        | Both in the grip; on Linux, needs [joycond](https://github.com/DanielOgorchock/joycond) |
| **Other gamepads** | Any controller with an SDL mapping  | Generic drawing                                 |
| **Unrecognized**   | DIY and uncommon devices            | Numbered list of all axes and buttons           |

Button mappings come from the community [SDL GameControllerDB](https://github.com/mdqinc/SDL_GameControllerDB). If yours is wrong or missing, see [Customization](#customization).

## Installation

Download the latest version for your operating system from the **[Releases](https://github.com/odevsa/gamepad/releases)** page. Packages are built for `x86_64` and `arm64`.

### Linux

Choose your preferred package format:

- **AppImage** (portable, single file):
  ```bash
  chmod +x gamepad-*.AppImage
  ./gamepad-*.AppImage
  ```
- **Debian / Ubuntu** (`.deb`):
  ```bash
  sudo apt install ./gamepad*.deb
  ```
- **Portable Tarball** (`.tar.xz`): Extract it and run the `gamepad` binary.

A working Vulkan driver is required.

### macOS

- Download `gamepad-*-macos-arm64.dmg` (Apple Silicon) or `gamepad-*-macos-x86_64.dmg` (Intel).
- Open the `.dmg` disk image and drag **Gamepad.app** to your `/Applications` directory.
- The app is not notarized by Apple. If macOS blocks the first launch, allow it in **System Settings → Privacy & Security**.

### Windows

- Download the `gamepad-*-windows-x86_64.exe` (or `gamepad-*-windows-arm64.exe`) installer and follow the setup wizard.

## Usage

Open Gamepad and connect a controller via USB or Bluetooth. It appears in the sidebar automatically. Use the **Tester** tab to check inputs and vibration, and the **Diagnostics** tab to check the sticks and triggers.

| Action                         | Shortcut                    |
| :----------------------------- | :-------------------------- |
| **Tester / Diagnostics tab**   | `Ctrl 1` / `Ctrl 2`         |
| **Previous / Next controller** | `Ctrl [` / `Ctrl ]`         |
| **Open or close Settings**     | `Ctrl ,` (`Cmd ,` on macOS) |
| **Close Settings**             | `Esc`                       |
| **Move focus**                 | `Tab` / `Shift Tab`         |
| **Quit**                       | `Ctrl Q` (`Cmd Q` on macOS) |

### Customization

Gamepad keeps its files in the configuration directory of your system:

| System      | Directory                                                |
| :---------- | :------------------------------------------------------- |
| **Linux**   | `~/.config/gamepad`                                      |
| **macOS**   | `~/Library/Application Support/io.github.odevsa.gamepad` |
| **Windows** | `%APPDATA%\odevsa\gamepad\config`                        |

| File                   | Purpose                                                                                                                 |
| :--------------------- | :---------------------------------------------------------------------------------------------------------------------- |
| `settings.json`        | Theme, language and deadzones, managed by the app                                                                       |
| `gamecontrollerdb.txt` | Optional. Your own SDL GameControllerDB lines, to fix button and axis mappings                                          |
| `layouts.json`         | Optional. Your own rules for which drawing a controller uses, in the format of [`data/layouts.json`](data/layouts.json) |

## Development & Building

You need Rust installed through [`rustup`](https://rustup.rs), which picks up the version pinned in [`rust-toolchain.toml`](rust-toolchain.toml), and Python 3 for `just lint` and `just verify`. On Debian or Ubuntu, install the system libraries too:

```bash
sudo apt install pkg-config libudev-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libvulkan-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev
```

Tasks are managed using [`just`](https://github.com/casey/just). A `Makefile` wrapper forwards to it, so `make dev` works like `just dev`.

| Command                 | Description                                                        |
| :---------------------- | :----------------------------------------------------------------- |
| `just dev`              | Run the app in development mode                                    |
| `just dev-log`          | Run the app with debug logs                                        |
| `just check`            | Type-check the workspace                                           |
| `just test`             | Run all tests                                                      |
| `just test-core`        | Run only the fast tests, without building the interface            |
| `just lint`             | Check formatting, clippy and the project rules                     |
| `just format`           | Format the code                                                    |
| `just verify`           | Run `lint` and `test`; must pass before a change is done           |
| `just preview-geometry` | Export the controller drawings as SVG                              |
| `just build-linux`      | Build the release binary into `dist/linux/` (same as `just build`) |
| `just build-windows`    | Cross-compile the Windows binary into `dist/windows/`              |
| `just build-macos`      | Build `Gamepad.app` into `dist/macos/` (requires macOS)            |
| `just icons`            | Regenerate the icons of every system from `assets/gamepad.svg`     |
| `just version <V>`      | Set the version everywhere (e.g. `0.2.0`)                          |
| `just release [os]`     | Test the release workflows locally using `act`                     |

The code is split into small crates with a pure core. Read the [architecture overview](docs/architecture/overview.md) to find your way around.

## Contributing

Contributions, bug reports, and suggestions are welcome! Feel free to open an [Issue](https://github.com/odevsa/gamepad/issues) if you find a bug or have an idea for a new feature.

This project is spec-driven: new behavior starts with an approved spec in [`docs/specs/`](docs/specs/README.md), so open an issue before you code a feature.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes and run `just verify`
4. Commit your changes (`git commit -m 'feat: Add amazing feature'`)
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

AI coding agents should start with [`CLAUDE.md`](CLAUDE.md).

## License

Gamepad is released under the [MIT license](LICENSE). The bundled Noto Sans fonts and SDL GameControllerDB keep their own licenses: [fonts](assets/fonts/LICENSE.txt) (SIL Open Font License 1.1), [database](data/sdl/LICENSE) (zlib).
