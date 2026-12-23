#!/usr/bin/env python3
"""Enforce the dependency rule of docs/architecture/overview.md §2 (NFR-ARCH-01).

Reads every workspace member's Cargo.toml and fails when a crate depends on
something it must not. Pure stdlib; runs on Linux, macOS and Windows.
"""
from __future__ import annotations

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# crate -> set of forbidden dependency names (workspace crates and frameworks)
FORBIDDEN: dict[str, set[str]] = {
    "gamepad-i18n": {"gamepad-core", "gamepad-theme", "gamepad-infra", "gamepad-ui", "gpui", "gpui_platform", "gilrs"},
    "gamepad-theme": {"gamepad-core", "gamepad-i18n", "gamepad-infra", "gamepad-ui", "gpui", "gpui_platform", "gilrs"},
    "gamepad-core": {"gamepad-infra", "gamepad-ui", "gpui", "gpui_platform", "gilrs", "directories", "sys-locale"},
    "gamepad-infra": {"gamepad-ui", "gpui", "gpui_platform"},
    "gamepad-ui": {"gamepad-core", "gamepad-infra", "gamepad-i18n", "gilrs"},
}


def deps_of(manifest: Path) -> set[str]:
    data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    names: set[str] = set()
    for section in ("dependencies", "build-dependencies"):
        names.update(data.get(section, {}).keys())
    for target in data.get("target", {}).values():
        names.update(target.get("dependencies", {}).keys())
    return names


def main() -> int:
    errors: list[str] = []
    for manifest in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        crate = manifest.parent.name
        rules = FORBIDDEN.get(crate)
        if rules is None:
            errors.append(f"{crate}: no dependency rule defined in scripts/check_architecture.py")
            continue
        for dep in sorted(deps_of(manifest) & rules):
            errors.append(f"{crate} must not depend on {dep} (docs/architecture/overview.md §2)")
    if errors:
        print("Architecture check FAILED:")
        for e in errors:
            print(f"  - {e}")
        return 1
    print("Architecture check passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
