# CLAUDE.md

Gamepad: a desktop gamepad/joystick tester in Rust with a gpui UI (Linux, Windows,
macOS). This file is the entry point for AI agents. Read it fully before any change.

## Golden rules
1. **Spec first.** No feature code without an *Approved* spec in `docs/specs/`.
   New feature → skill `spec-new`. Implementing → skill `spec-implement`.
   Behaviour not covered by a spec → stop and ask the product owner.
2. **Ask one question at a time** when a requirement is ambiguous or contradicts a
   spec, an ADR or the legacy behaviour. Record the answer in the spec.
3. **Respect the dependency rule** (`docs/architecture/overview.md` §2). Core is
   pure; infra has no gpui; `gamepad-ui` has no domain imports.
4. **Single source of truth** (overview §4): no duplicated state, colours only from
   `gamepad-theme`, strings only from `gamepad-i18n`, layout rules only in
   `data/layouts.json`, version only in the workspace `Cargo.toml`.
5. **Tests cite requirement IDs** (`// FR-004-01`). Every FR needs a test unless the
   spec marks it *manual*.
6. **Done = `just verify` green** (fmt, clippy -D warnings, architecture and
   convention scripts, all tests).
7. `reference/` is the legacy app: **read-only**, never edited, never built into
   the product (a hook blocks edits).

## Map
| Need | Go to |
|------|-------|
| Why / what | `docs/specs/README.md` (index + NFRs), `docs/reference-analysis.md` |
| How it is built | `docs/architecture/overview.md`, `docs/architecture/adr/` |
| Code style, tests, UI rules | `docs/conventions/{coding,testing,ui}.md` |
| Domain + application logic | `crates/gamepad-core/src/` (`state.rs` is the reducer) |
| Translations | `crates/gamepad-i18n/src/` (`keys.rs`, `locales/*.rs`) |
| Colours / tokens | `crates/gamepad-theme/src/` |
| gilrs, files, OS locale | `crates/gamepad-infra/src/` |
| UI components + icons | `crates/gamepad-ui/src/`, `assets/icons/` |
| Temporary workarounds for libraries | `grep -rn "WORKAROUND("`; removal steps in the ADR they cite (gilrs hot-plug: ADR-0011) |
| Screens, wiring | `src/app/`, `src/views/` |
| Controller layouts (name, labels, drawing) | `crates/gamepad-core/src/layout/`, one file per controller |
| Layout detection data | `data/layouts.json` |
| Button/axis mappings | `data/gamecontrollerdb_extra.txt` (ours), `data/sdl/` (upstream, do not edit) |

## Commands (justfile)
```sh
just dev          # run the app (debug)
just test-core    # fast: tests of pure crates (no gpui build)
just test         # all tests
just lint         # fmt --check + clippy -D warnings + scripts
just verify       # lint + test  ← must pass before you say "done"
just format       # cargo fmt
just preview-geometry  # controller drawings → target/geometry-preview/*.svg (review without a GUI)
```
The toolchain is pinned in `rust-toolchain.toml` (gpui 0.3 needs Rust ≥ 1.98).

## Skills (`.claude/skills/`)
| Skill | Use when |
|-------|----------|
| `spec-new` | writing a new spec or amending one |
| `spec-implement` | implementing an approved spec end-to-end |
| `add-translation-key` | adding/changing user-visible text |
| `add-locale` | adding a new language |
| `add-theme` | adding a colour theme |
| `add-ui-component` | adding a reusable component to `gamepad-ui` |
| `add-controller-layout` | supporting a new controller family or detection rule |
| `verify` | running the quality gate and fixing failures |
| `run-app` | launching the app and the manual UI checklist |

## Agents (`.claude/agents/`)
`spec-writer` (drafts specs), `architect-reviewer` (layering/SSOT review),
`test-engineer` (writes tests from requirement IDs), `ui-reviewer` (theme/i18n/UX
review of views). Use them for review before declaring a spec Done.

## Hooks (`.claude/settings.json` + `.claude/hooks/`)
* PreToolUse: block edits under `reference/`.
* PostToolUse: `rustfmt` on edited `.rs` files.
* Stop: when Rust files changed, run architecture/convention checks and
  `just test-core`; failures are reported back to you to fix.

## gpui 0.3 cheat sheet (verified against the crate)
* App start: `gpui_platform::application().run(|cx: &mut App| { … })`.
* `cx.open_window(opts, |window, cx| cx.new(|cx| View::new(window, cx)))` returns a
  `Task`; call `.detach_and_log_err(cx)`.
* Views: `impl Render for V { fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement }`.
  Components: `#[derive(IntoElement)] struct C; impl RenderOnce for C { fn render(self, window, cx: &mut App) -> impl IntoElement }`.
* Async: `cx.spawn(async move |this: WeakEntity<V>, cx: &mut AsyncApp| { … this.update(cx, |v, cx| …) })`.
* OS appearance: `window.appearance()`, `cx.observe_window_appearance(window, |v, window, cx| …)`.
* Vector drawing: `canvas(prepaint, |bounds, state, window, cx| window.paint_path(path, color))`,
  paths via `PathBuilder::stroke(px(w))` / `PathBuilder::fill()`.
* Actions: `actions!(gamepad, [Quit, …])`, `cx.bind_keys([KeyBinding::new("ctrl-q", Quit, None)])`,
  `.on_action(cx.listener(|v, _: &Quit, window, cx| …))`.
* Globals: `impl Global for T`, `cx.set_global(t)`, `cx.global::<T>()`.

## Language
Code, comments, docs and commit messages in English. Talk to the product owner in
the language they use (Brazilian Portuguese).
