# ADR-0006: Typed i18n keys checked at compile time

**Status:** Accepted (2026-12-21)

## Context
Legacy strings were hard-coded in two languages (BUG-13). We need en, es and pt-BR
now and more later, with the OS language as default.

## Decision
Follow the `../mesh` pattern: a `TextKey` enum and one Rust file per locale with an
exhaustive `match`. A missing translation is a **compile error**, not a runtime
fallback. `Language` has `ALL`, a BCP-47 `code()`, a native `name()`, and
`detect(locale: &str)` (pure, tested). Language preference = `System` | a language.
Strings with values use `{name}` placeholders filled by `fmt(key, &[("name", v)])`.

## Consequences
* Adding a key forces every locale to be updated in the same change.
* Adding a locale = one file + one enum variant (skill `add-locale`).
* No external i18n runtime or file loading.
