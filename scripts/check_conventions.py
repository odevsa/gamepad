#!/usr/bin/env python3
"""Mechanical checks for docs/conventions (NFR-ARCH-02, NFR-QUAL-03, NFR-UX-03).

Rules (test modules after `#[cfg(test)]` are ignored):
  C1 colour literals (rgb(0x.., rgba(0x.., hsla(.., Rgba(0x..) only in gamepad-theme
     and the theme bridge crates/gamepad-ui/src/theme.rs
  C2 no println!/eprintln!/dbg!
  C3 no .unwrap()/.expect( outside src/main.rs
  C4 no user-visible string literal passed to .child("Text") in src/views or gamepad-ui
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = [ROOT / "src", *sorted((ROOT / "crates").glob("*/src"))]

COLOR_ALLOWED = ("crates/gamepad-theme/", "crates/gamepad-ui/src/theme.rs")
COLOR_RE = re.compile(r"\b(rgb|rgba|hsla|Rgba)\(\s*(0x|[0-9.])")
PRINT_RE = re.compile(r"\b(println|eprintln|dbg)!\(")
UNWRAP_RE = re.compile(r"\.(unwrap|expect)\(")
CHILD_LITERAL_RE = re.compile(r"\.child\(\s*\"[^\"]*[A-Za-z]{2,}[^\"]*\"\s*\)")
UNWRAP_ALLOWED = ("src/main.rs",)


def production_lines(path: Path):
    for no, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.strip().startswith("#[cfg(test)]"):
            return
        stripped = line.split("//", 1)[0] if "\"" not in line else line
        if line.lstrip().startswith("//"):
            continue
        yield no, stripped


def main() -> int:
    errors: list[str] = []
    for base in SOURCES:
        if not base.exists():
            continue
        for path in sorted(base.rglob("*.rs")):
            rel = path.relative_to(ROOT).as_posix()
            for no, line in production_lines(path):
                where = f"{rel}:{no}"
                if COLOR_RE.search(line) and not rel.startswith(COLOR_ALLOWED):
                    errors.append(f"C1 {where}: colour literal outside gamepad-theme")
                if PRINT_RE.search(line):
                    errors.append(f"C2 {where}: use the log crate instead of print macros")
                if UNWRAP_RE.search(line) and rel not in UNWRAP_ALLOWED:
                    errors.append(f"C3 {where}: unwrap/expect outside tests and main")
                if (rel.startswith("src/views/") or rel.startswith("crates/gamepad-ui/")) and CHILD_LITERAL_RE.search(line):
                    errors.append(f"C4 {where}: user-visible literal; use t(TextKey::..)")
    if errors:
        print("Convention check FAILED:")
        for e in errors:
            print(f"  - {e}")
        return 1
    print("Convention check passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
