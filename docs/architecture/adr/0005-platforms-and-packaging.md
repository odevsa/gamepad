# ADR-0005: Linux, Windows and macOS following ../mesh

**Status:** Accepted (2026-12-21)

## Context
Legacy releases were Linux-only. gpui and gilrs support Linux, Windows and macOS.
The product owner already has a working multi-platform pattern in `../mesh`.

## Decision
Mirror `../mesh`:
* `justfile` as the canonical task runner, `Makefile` as a thin wrapper;
* `packaging/{linux,macos,windows,scripts}` with `generate-icons.sh`;
* three release workflows (`release-linux.yml` → .deb/.tar.xz/AppImage for x86_64
  and arm64, `release-windows.yml` → NSIS installer for x86_64 and arm64,
  `release-macos.yml` → .dmg for arm64 and x86_64). The quality gate is local (`just verify`): the original
  `ci.yml` was removed on 2026-12-22 (spec 011);
* `build.rs` embeds the Windows icon/metadata with `winres`.

## Consequences
* OS-specific code is only allowed in `gamepad-infra` and `packaging/`.
* Rumble (force feedback) is available where gilrs supports it (Linux, Windows); the
  UI hides it when `ff_supported == false`.
