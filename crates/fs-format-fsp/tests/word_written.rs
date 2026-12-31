//! `word_written`: the read-only columns the module's own word may write; a subset of the read-only names.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, parse_module};

const SEQUENCE: &str = "{ name = \"sequence\", basic = \"integer\", read_only = true }";

fn with(kind_lines: &str) -> String {
    sheet("", kind_lines, &[SEQUENCE], "")
}

#[test]
fn a_read_only_field_may_be_word_written() {
    let sheet = parse_module(&with("word_written = [\"sequence\"]")).unwrap();
    assert_eq!(sheet.kinds[0].word_written, ["sequence"]);
    assert_eq!(sheet.kinds[0].read_only, ["sequence"]);
}

#[test]
fn no_key_is_an_empty_list() {
    let sheet = parse_module(&with("")).unwrap();
    assert_eq!(sheet.kinds[0].word_written.len(), 0);
}

#[test]
fn a_name_that_is_not_read_only_or_not_a_field_is_refused() {
    let place = "kinds[0].word_written";
    assert_eq!(
        refused(&with("word_written = [\"title\"]")),
        at(Fault::WordWrittenInvalid, place)
    );
    assert_eq!(
        refused(&with("word_written = [\"nothing\"]")),
        at(Fault::WordWrittenInvalid, place)
    );
    assert_eq!(
        refused(&with("word_written = [\"Sequence\"]")),
        at(Fault::NameInvalid, place)
    );
}

#[test]
fn a_name_is_given_once() {
    assert_eq!(
        refused(&with("word_written = [\"sequence\", \"sequence\"]")).0,
        Fault::WordWrittenTwice
    );
}

#[test]
fn a_read_only_part_column_is_named_part_star_column() {
    let part = "[[kinds.part]]\nname = \"people\"\nmax = 8\nfield = [\n  { name = \"who\", basic = \"text\", required = true },\n  { name = \"state\", basic = \"text\", read_only = true },\n]\n";
    let ok = sheet("", "word_written = [\"people-*-state\"]", &[], part);
    let parsed = parse_module(&ok).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(parsed.kinds[0].word_written, ["people-*-state"]);
    let writable = sheet("", "word_written = [\"people-*-who\"]", &[], part);
    assert_eq!(refused(&writable).0, Fault::WordWrittenInvalid);
}
