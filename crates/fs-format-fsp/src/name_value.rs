//! The value rule of the field type `name`: the one kebab rule of fs-core-value, not a copy.
//!
//! Pattern: Facade - one function the host asks for every value of a `name` column; the rule itself lives in
//! `fs_core_value::check_kebab` (1 to 63 bytes, the same function every other name asks).

/// Whether `text` is a value of a `name` column: a kebab word (`fs_core_value::check_kebab`).
#[must_use]
pub fn is_name_value(text: &str) -> bool {
    fs_core_value::check_kebab(text).is_ok()
}
