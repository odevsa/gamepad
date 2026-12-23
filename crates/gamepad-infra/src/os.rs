//! Operating-system queries (FR-006-10).

/// The OS UI locale (e.g. `pt-BR`, `en_US.UTF-8`), if available.
pub fn locale() -> Option<String> {
    sys_locale::get_locale()
}
