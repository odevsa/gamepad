---
name: add-translation-key
description: Add or change user-visible text through gamepad-i18n typed keys. Use whenever a view needs a new label, message, tooltip or any text shown to the user.
---

# Add a translation key

1. Add the variant to `TextKey` in `crates/gamepad-i18n/src/keys.rs`, grouped with
   its screen, with a `///` comment describing where it appears.
2. Add the translation to **every** file in `crates/gamepad-i18n/src/locales/`
   (`en.rs`, `es.rs`, `pt_br.rs`, …). The `match` is exhaustive: the build fails
   until every locale has it. Never copy English into other locales as a
   placeholder; translate properly (pt-BR uses Brazilian terms: "controle",
   "gatilho", "zona morta", "vibração").
3. Placeholders: `{name}` with identical names in all locales (a test checks it).
   Render with `i18n.fmt(TextKey::X, &[("name", value)])`.
4. Use it in the view: `t(cx, TextKey::X)`. Never a string literal.
5. `just test-core`.
