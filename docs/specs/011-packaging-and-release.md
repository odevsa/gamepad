# 011: Packaging & release

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** ADR-0005, REF-08..REF-10

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-011-01 | `just` is the task runner (`dev`, `check`, `test`, `lint`, `format`, `verify`, `build-*`, `icons`, `version`, `release`); `make <target>` forwards to `just`. | manual |
| ~~FR-011-02~~ | ~~`ci.yml` runs fmt, clippy (`-D warnings`), architecture/convention scripts and tests on Linux, Windows and macOS for pushes and PRs.~~ Removed, see Amendments. | — |
| FR-011-03 | `release-linux.yml`: .deb, .tar.xz, AppImage for x86_64 and arm64. | CI |
| FR-011-04 | `release-windows.yml`: NSIS installer for x86_64 and arm64 with the app icon. | CI |
| FR-011-05 | `release-macos.yml`: ad-hoc signed `Gamepad.app` in a .dmg for arm64 and x86_64. | CI |
| FR-011-06 | Artifact names: `gamepad-<version>-<os>-<arch>.<ext>`. | CI |
| FR-011-07 | `just version X.Y.Z` updates `Cargo.toml` workspace version and the NSIS script. | manual |
| FR-011-08 | App id `io.github.odevsa.gamepad`; desktop entry name "Gamepad", categories `Game;Utility;`. | manual |

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-22 | FR-011-02 removed, `ci.yml` deleted, no replacement. Checks run locally with `just verify`. | Product owner does not want a CI workflow. |
