---
name: spec-implement
description: Implement an Approved spec end-to-end (core → infra → ui → views) with tests citing requirement IDs. Use when asked to build, implement or finish a spec or feature.
---

# Implement a spec

0. Confirm the spec status is `Approved` (else run `spec-new` first). Set it to
   `Implementing` in the spec and in `docs/specs/README.md`.
1. Plan by layer, inside-out. For each requirement decide the crate:
   * pure rules/state → `gamepad-core` (reducer in `state.rs`, new `Action`/`Effect`
     variants if needed);
   * text → `gamepad-i18n` (skill `add-translation-key`);
   * colours/tokens → `gamepad-theme`;
   * OS/devices/files → `gamepad-infra` behind a core port;
   * reusable widget → `gamepad-ui` (skill `add-ui-component`);
   * screen wiring → `src/views/`, `src/app/`.
2. Write tests first for core requirements: one or more `#[test]` per FR with a
   `// FR-NNN-xx` comment. Run `just test-core` until green.
3. Implement outward layers. Views only read `&AppState` and dispatch `Action`s via
   `AppModel::dispatch`; never call infra.
4. Run `just verify`. Fix everything (never silence clippy without a comment).
5. Fill the spec's Traceability table (requirement → file → test). Run
   `python3 scripts/check_traceability.py` and close gaps.
6. Manual checks for `manual` requirements via skill `run-app`.
7. Ask the `architect-reviewer` and (for UI) `ui-reviewer` agents to review; address
   findings. Then mark the spec `Done`.
