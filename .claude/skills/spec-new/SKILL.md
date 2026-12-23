---
name: spec-new
description: Write a new feature spec (or amend an existing one) in docs/specs before any code. Use when the user asks for a new feature, a behaviour change, or when implementation reveals behaviour no spec covers.
---

# Write or amend a spec

1. Read `docs/specs/README.md` (lifecycle, ID rules, NFRs), `docs/architecture/overview.md`
   and every spec the feature touches.
2. Check the market: how do popular gamepad testers (gamepad-tester.com,
   Steam Input, gamepadla, hardwaretester) solve it? Prefer proven behaviour.
3. Pick the next free number `NNN` (never reuse). Copy `docs/specs/_template.md` to
   `docs/specs/NNN-kebab-title.md`.
4. Fill Problem, Scope (In/Out), Requirements (`FR-NNN-xx`, one testable sentence
   each, with a Verification column: `unit: <module>` or `manual`), Acceptance
   criteria (Gherkin), Design notes (types, modules, which crate, data flow).
5. Validate the design against the dependency rule and the single-source-of-truth
   table. If it needs a new architectural decision, add an ADR in
   `docs/architecture/adr/` and link it.
6. Open questions: ask the product owner **one at a time** (AskUserQuestion with a
   recommended option first). Record each answer in the spec.
7. Add the spec to the index in `docs/specs/README.md` with status `Draft`; switch to
   `Approved` only after the product owner agrees.

Amending an Approved spec: never edit requirement text in place; strike it through,
add a new ID, and log it in the *Amendments* table.
