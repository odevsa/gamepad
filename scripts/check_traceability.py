#!/usr/bin/env python3
"""List functional requirements (FR-NNN-xx) that no test cites (NFR-QUAL-02).

Requirements whose Verification column is only `manual`, `compile-time`, `CI`,
`script` or `code review` are skipped. Use --strict to fail on gaps.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ROW_RE = re.compile(r"^\|\s*(FR-\d{3}-\d{2})\s*\|.*\|\s*([^|]+)\|\s*$")
NON_UNIT = ("manual", "compile-time", "ci", "script", "code review")


def main() -> int:
    required: dict[str, str] = {}
    for spec in sorted((ROOT / "docs/specs").glob("[0-9][0-9][0-9]-*.md")):
        for line in spec.read_text(encoding="utf-8").splitlines():
            m = ROW_RE.match(line)
            if m:
                verification = m.group(2).strip().lower()
                if "unit" in verification or not verification.startswith(NON_UNIT):
                    required[m.group(1)] = spec.name
    cited: set[str] = set()
    for path in [*ROOT.glob("src/**/*.rs"), *ROOT.glob("crates/**/*.rs")]:
        cited.update(re.findall(r"FR-\d{3}-\d{2}", path.read_text(encoding="utf-8")))
    missing = sorted(set(required) - cited)
    for fr in missing:
        print(f"untested: {fr} ({required[fr]})")
    print(f"Traceability: {len(required) - len(missing)}/{len(required)} unit-verifiable requirements cited by code/tests.")
    return 1 if missing and "--strict" in sys.argv else 0


if __name__ == "__main__":
    sys.exit(main())
