---
name: add-locale
description: Add a new UI language to gamepad-i18n. Use when the user asks to support another language/locale.
---

# Add a locale

1. Ask the product owner which regional variant (e.g. `fr` vs `fr-CA`) if ambiguous.
2. In `crates/gamepad-i18n/src/language.rs`: add the `Language` variant, extend
   `ALL`, `code()` (BCP-47), `name()` (native name), and the detection table in
   `detect()` (region-specific first, then language-only).
3. Create `crates/gamepad-i18n/src/locales/<code>.rs` by copying `en.rs` and
   translating every entry. Register it in `locales/mod.rs`.
4. Extend the detection tests (`language::tests`) with the new locale strings
   (`xx_YY.UTF-8`, `xx-YY`, `xx`).
   If the embedded Noto Sans lacks the script, add installed font families for it to
   `crates/gamepad-ui/src/font.rs` (FR-010-07).
5. Add the NSIS language to `packaging/windows/gamepad.nsi` if available.
6. `just test-core` and update spec 006 (Amendments) with the new language.
