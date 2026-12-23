# Specs: how this project is built

This project uses **spec-driven development**. Code exists to satisfy a spec; a
spec exists before the code.

## Lifecycle

```
Draft ──► Approved ──► Implementing ──► Done
  ▲                                       │
  └────────── (new spec / amendment) ◄────┘
```

1. **Draft**: write `NNN-kebab-title.md` from [`_template.md`](_template.md)
   (skill: `spec-new`). Ask the product owner about every open question.
2. **Approved**: the product owner agreed. Requirements are frozen; changes need an
   *Amendments* entry at the bottom of the spec.
3. **Implementing**: skill `spec-implement`. Each requirement ID gets at least one
   test whose name or doc comment cites the ID (e.g. `// FR-002-03`).
4. **Done**: all acceptance criteria pass; `just verify` is green; the
   traceability table at the bottom of the spec is filled in.

## Requirement IDs

* `FR-NNN-xx`: functional requirement of spec NNN.
* `NFR-<AREA>-xx`: cross-cutting non-functional requirement (see below).
* `BUG-xx` / `REF-xx`: items of the [reference analysis](../reference-analysis.md).

Rules: IDs are never reused or renumbered. Deleted requirements stay listed with
~~strikethrough~~ and a reason.

## Index

| Spec | Title | Status |
|------|-------|--------|
| [001](001-device-discovery.md) | Device discovery & selection | Implementing |
| [002](002-input-pipeline.md) | Input pipeline | Implementing |
| [003](003-controller-visualization.md) | Controller visualisation (Tester) | Implementing |
| [004](004-diagnostics.md) | Diagnostics | Implementing |
| [005](005-theming.md) | Theming | Implementing |
| [006](006-i18n.md) | Internationalisation | Implementing |
| [007](007-settings-persistence.md) | Settings & persistence | Implementing |
| [008](008-layouts-and-mappings.md) | Layouts & mappings | Implementing |
| [009](009-rumble.md) | Rumble test | Implementing |
| [010](010-component-library.md) | Component library | Implementing |
| [011](011-packaging-and-release.md) | Packaging & release | Implementing |
| [012](012-window-chrome.md) | Window chrome | Implementing |

## Cross-cutting non-functional requirements

| ID | Requirement |
|----|-------------|
| NFR-PERF-01 | Input-to-pixel latency ≤ 1 frame after OS delivery. |
| NFR-PERF-02 | Idle CPU ≈ 0 %: no busy polling. The input thread blocks; it wakes at most 20×/s only to service backend commands (ADR-0007). No UI timers when idle. |
| NFR-PERF-03 | No heap allocation per input event in the hot path. |
| NFR-PERF-04 | One `cx.notify()` per drained event batch. |
| NFR-PERF-05 | Cold start to first frame < 500 ms on a release build. |
| NFR-ARCH-01 | Dependency rule of [overview §2](../architecture/overview.md) holds (`scripts/check-architecture.sh`). |
| NFR-ARCH-02 | Single sources of truth of [overview §4](../architecture/overview.md) hold. |
| NFR-QUAL-01 | `cargo clippy --workspace --all-targets -- -D warnings` clean. |
| NFR-QUAL-02 | Every FR has at least one unit test citing its ID, unless the spec marks it *manual*. |
| NFR-QUAL-03 | No `unwrap()`/`expect()` outside tests and `main` start-up. |
| NFR-UX-01 | All interactive elements are keyboard reachable and show a focus ring. |
| NFR-UX-02 | Text/background contrast ≥ 4.5:1 for body text in every theme (tested). |
| NFR-UX-03 | No user-visible string literal outside locale files. |
| NFR-UX-04 | Minimum window 800×560; layout stays usable from 800 px to 4K. |
