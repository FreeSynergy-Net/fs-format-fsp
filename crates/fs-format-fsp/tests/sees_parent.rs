//! `sees = [{ parent = true }]`: the sight of a record follows its parent; the kind must have a `follows` field, and the entry stands once.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, Sees, parse_module};

const PARENT_KIND: &str = "\n[[kinds]]\nkind = \"folders\"\nobject = \"Folder\"\nnames = \"title\"\nfield = [\n  { name = \"title\", basic = \"text\", required = true },\n]\n";
const FOLLOWS: &str = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, read_only = true, follows = true }";
const SHARED: &str = "{ name = \"shared\", basic = \"flag\", read_only = true }";

fn text(lines: &str, fields: &[&str]) -> String {
    sheet("", lines, fields, PARENT_KIND)
}

#[test]
fn a_kind_that_follows_a_parent_may_see_through_it() {
    let parsed = parse_module(&text("sees = [{ parent = true }]", &[FOLLOWS])).expect("reads");
    assert_eq!(parsed.kinds[0].sees, [Sees::Parent]);
}

#[test]
fn parent_stands_beside_other_entries() {
    let lines = "sees = [{ shared = true }, { parent = true }]";
    let parsed = parse_module(&text(lines, &[FOLLOWS, SHARED])).expect("reads");
    assert_eq!(
        parsed.kinds[0].sees,
        [Sees::Flag("shared".to_owned()), Sees::Parent]
    );
}

#[test]
fn a_kind_without_a_follows_field_is_refused() {
    assert_eq!(
        refused(&text("sees = [{ parent = true }]", &[])),
        at(Fault::SeesParentWithoutFollows, "kinds[0].sees[0].parent")
    );
}

#[test]
fn parent_stands_at_most_once() {
    assert_eq!(
        refused(&text(
            "sees = [{ parent = true }, { parent = true }]",
            &[FOLLOWS]
        )),
        at(Fault::SeesEntryTwice, "kinds[0].sees[1]")
    );
}

#[test]
fn parent_false_or_with_another_key_is_refused() {
    assert_eq!(
        refused(&text("sees = [{ parent = false }]", &[FOLLOWS])).0,
        Fault::SeesUnknown
    );
    assert_eq!(
        refused(&text(
            "sees = [{ parent = true, shared = true }]",
            &[FOLLOWS, SHARED]
        ))
        .0,
        Fault::KeyUnknown
    );
}
