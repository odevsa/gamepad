# Testing conventions

* Unit tests live in a `#[cfg(test)] mod tests` at the bottom of the file under
  test. Larger fixtures go to `crates/<crate>/tests/`.
* Every functional requirement has at least one test citing its ID in a comment
  (`// FR-004-01`). `scripts/check-traceability.sh` lists requirements with no test.
* Tests are deterministic: no sleeps, no real clock, no real gamepads, no network.
  Time is passed in (`Timestamp`), filesystem tests use `tempfile::tempdir()`.
* Float assertions use `approx_eq(a, b)` from `gamepad_core::test_util` (epsilon 1e-5).
* Fast loop while coding: `just test-core` (pure crates only, no gpui build).
  Before finishing: `just verify` (fmt + clippy + scripts + all tests).
* gpui rendering is verified manually with the checklist in
  `.claude/skills/run-app/SKILL.md`.
