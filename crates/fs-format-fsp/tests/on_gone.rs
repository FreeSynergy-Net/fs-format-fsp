//! `on_gone`: what the host does with a reference column when the record it points at is gone.

mod common;

use common::{at, sheet};
use fs_format_fsp::{Fault, GoneWord, parse_module};

fn with(field: &str) -> String {
    sheet("", "", &[field], "")
}

#[test]
fn a_reference_with_on_gone_clear_is_listed() {
    let parsed = parse_module(&with(
        "{ name = \"person\", basic = \"reference\", target = \"Person\", on_gone = \"clear\" }",
    ))
    .unwrap();
    assert_eq!(
        parsed.kinds[0].on_gone,
        [("person".to_owned(), GoneWord::Clear)]
    );
    assert_eq!(GoneWord::Clear.word(), "clear");
}

#[test]
fn an_unknown_on_gone_word_is_refused() {
    let field =
        "{ name = \"person\", basic = \"reference\", target = \"Person\", on_gone = \"cascade\" }";
    assert_eq!(
        common::refused(&with(field)),
        at(Fault::OnGoneUnknown, "kinds[0].field[1].on_gone")
    );
}

#[test]
fn on_gone_on_a_field_that_is_no_reference_is_refused() {
    let field = "{ name = \"note\", basic = \"text\", on_gone = \"clear\" }";
    assert_eq!(
        common::refused(&with(field)),
        at(Fault::OnGoneNotRef, "kinds[0].field[1].on_gone")
    );
}

#[test]
fn no_on_gone_key_is_an_empty_list() {
    let parsed = parse_module(&with("{ name = \"note\", basic = \"text\" }")).unwrap();
    assert_eq!(parsed.kinds[0].on_gone.len(), 0);
}

#[test]
fn on_gone_on_a_required_reference_is_accepted() {
    // `required` governs the write (never written without a live target), `on_gone` the read (it may read empty while the target is gone).
    let field = "{ name = \"person\", basic = \"reference\", target = \"Person\", required = true, on_gone = \"clear\" }";
    let parsed = parse_module(&with(field)).unwrap();
    assert_eq!(
        parsed.kinds[0].on_gone,
        [("person".to_owned(), GoneWord::Clear)]
    );
}

#[test]
fn on_gone_on_a_multiple_reference_is_refused_never_dropped() {
    let field = "{ name = \"people\", basic = \"reference\", target = \"Person\", multiple = true, max = 2, on_gone = \"clear\" }";
    let (fault, _) = common::refused(&with(field));
    assert_eq!(fault, Fault::MultipleUnsupported);
}
