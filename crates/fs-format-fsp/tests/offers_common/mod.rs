//! Shared helpers of the offers rows: the real sheets of the module repos and small builders over the common sheet.
//!
//! Pattern: Test helpers.

#![allow(dead_code, reason = "each test file uses a part of the helpers")]

use fs_format_fsp::{KindOffers, KindSource, parse_module};

use crate::common::with_parts;

pub const DOCUMENT: &str = include_str!("../sheets/document-8d98e1e.toml");
pub const MESSAGE: &str = include_str!("../sheets/message-e4a4df1.toml");

/// The document sheet with the data fixes the format asks for (`mediaType` a choice, `sees` an array, `max` on `labels`), the
/// same three as the real-sheet rows of `sheets.rs`.
pub fn document_fixed() -> String {
    DOCUMENT
        .replace(
            "basic = \"mediaType\",",
            "basic = \"choice\", choices = [\"commonmark\"],",
        )
        .replace(
            "sees = { via = \"author\" }",
            "sees = [{ via = \"author\" }]",
        )
        .replace("multiple = true,", "multiple = true, max = 32,")
}

pub fn kind_named(text: &str, name: &str) -> KindSource {
    // the fixtures are the real files of the module repos without the fsp header: it is put in front here
    parse_module(&format!("format = \"fsp/1\"\nrole = \"module\"\n{text}"))
        .expect("a real sheet")
        .kinds
        .into_iter()
        .find(|kind| kind.kind == name)
        .expect("the kind")
}

pub fn first(text: &str) -> KindSource {
    parse_module(text).expect(text).kinds.remove(0)
}

pub fn words(offers: &KindOffers) -> Vec<&str> {
    offers.words.iter().map(String::as_str).collect()
}

pub fn item_words(offers: &KindOffers) -> Vec<&str> {
    offers
        .words
        .iter()
        .map(String::as_str)
        .filter(|word| word.starts_with("item"))
        .collect()
}

pub fn part(extra: &str) -> String {
    with_parts(&format!(
        "{{ name = \"lines\", max = 5, {extra} field = [ {{ name = \"text\", basic = \"text\" }}, {{ name = \"qty\", basic = \"integer\", read_only = true }} ] }}"
    ))
}
