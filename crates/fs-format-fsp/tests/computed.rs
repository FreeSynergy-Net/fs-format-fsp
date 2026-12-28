//! `computed` and `one_per_owner`: a column the host fills from the stamp, and at most one live record per owner.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{ComputedWord, Fault, parse_module};

const DESCRIBES: &str =
    "{ name = \"describes\", basic = \"text\", read_only = true, computed = \"actor\" }";

fn with(kind_lines: &str, field: &str) -> String {
    sheet("", kind_lines, &[field], "")
}

#[test]
fn a_computed_column_is_a_word_written_read_only_column() {
    let parsed = parse_module(&with("word_written = [\"describes\"]", DESCRIBES)).unwrap();
    assert_eq!(
        parsed.kinds[0].computed,
        [("describes".to_owned(), ComputedWord::Actor)]
    );
    assert_eq!(ComputedWord::Actor.word(), "actor");
}

#[test]
fn a_computed_column_that_is_not_word_written_is_refused() {
    assert_eq!(
        refused(&with("", DESCRIBES)).0,
        Fault::ComputedNotWordWritten
    );
}

#[test]
fn an_unknown_computed_word_is_refused() {
    let field = "{ name = \"describes\", basic = \"text\", read_only = true, computed = \"now\" }";
    assert_eq!(
        refused(&with("word_written = [\"describes\"]", field)),
        at(Fault::ComputedUnknown, "kinds[0].field[1].computed")
    );
}

#[test]
fn no_computed_key_is_an_empty_list() {
    let parsed = parse_module(&with("", "{ name = \"note\", basic = \"text\" }")).unwrap();
    assert_eq!(parsed.kinds[0].computed.len(), 0);
}

#[test]
fn one_per_owner_is_a_flag() {
    let field = "{ name = \"note\", basic = \"text\" }";
    assert!(
        parse_module(&with("one_per_owner = true", field))
            .unwrap()
            .kinds[0]
            .one_per_owner
    );
    assert!(!parse_module(&with("", field)).unwrap().kinds[0].one_per_owner);
    assert_eq!(
        refused(&with("one_per_owner = \"yes\"", field)).0,
        Fault::TypeWrong
    );
}

#[test]
fn a_computed_column_is_read_only_and_holds_an_id() {
    let writable = "{ name = \"describes\", basic = \"text\", computed = \"actor\" }";
    assert_eq!(refused(&with("", writable)).0, Fault::ComputedNotReadOnly);
    let number =
        "{ name = \"describes\", basic = \"integer\", read_only = true, computed = \"actor\" }";
    assert_eq!(
        refused(&with("word_written = [\"describes\"]", number)).0,
        Fault::ComputedTypeWrong
    );
}
