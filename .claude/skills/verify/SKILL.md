---
name: verify
description: Run the full quality gate (fmt, clippy, architecture/convention scripts, tests, traceability) and fix failures. Use before declaring any task done or when the stop hook reports failures.
---

# Verify

1. `just verify` (= `just lint` + `just test`).
2. For each failure, fix the cause:
   * clippy: change the code; `#[allow]` only with a justification comment;
   * `check_architecture.py`: move the code to the right crate or add a port in core —
     never relax the rule table without an ADR;
   * `check_conventions.py`: colours → theme token; strings → `TextKey`;
     `unwrap` → propagate the error or handle it; prints → `log::`;
   * failing test: decide whether code or test is wrong by reading the cited
     requirement in the spec, not by guessing.
3. `python3 scripts/check_traceability.py`: add tests for untested FRs you touched.
4. Report exactly what ran and its result. Never claim green without running it.
