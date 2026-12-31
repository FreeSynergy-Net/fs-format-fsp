//! `follows`: the reference by which a record follows its parent (hidden while the parent is gone, removed with it).

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, parse_module};

const PARENT_KIND: &str = "\n[[kinds]]\nkind = \"folders\"\nobject = \"Folder\"\nnames = \"title\"\nfield = [\n  { name = \"title\", basic = \"text\", required = true },\n]\n";

fn with(field: &str) -> String {
    sheet("", "", &[field], PARENT_KIND)
}

const GOOD: &str = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, read_only = true, follows = true }";

#[test]
fn a_required_read_only_reference_to_a_kind_of_the_sheet_follows() {
    let parsed = parse_module(&with(GOOD)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(parsed.kinds[0].follows.as_deref(), Some("folder"));
    assert_eq!(parsed.kinds[1].follows, None);
}

#[test]
fn follows_on_a_field_that_is_no_reference_is_refused() {
    let field =
        "{ name = \"note\", basic = \"text\", required = true, read_only = true, follows = true }";
    assert_eq!(
        refused(&with(field)),
        at(Fault::FollowsNotRef, "kinds[0].field[1].follows")
    );
}

#[test]
fn follows_on_a_reference_that_is_not_required_is_refused() {
    let field = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", read_only = true, follows = true }";
    assert_eq!(
        refused(&with(field)),
        at(Fault::FollowsNotRequired, "kinds[0].field[1].follows")
    );
}

#[test]
fn follows_on_a_reference_that_is_not_read_only_is_refused() {
    let field = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, follows = true }";
    assert_eq!(
        refused(&with(field)),
        at(Fault::FollowsNotReadOnly, "kinds[0].field[1].follows")
    );
}

#[test]
fn follows_on_a_parent_outside_the_sheet_is_refused() {
    let field = "{ name = \"person\", basic = \"reference\", target = \"Person\", required = true, read_only = true, follows = true }";
    assert_eq!(refused(&with(field)).0, Fault::FollowsTargetOutside);
}

#[test]
fn two_followers_in_one_kind_are_refused() {
    let second = "{ name = \"other\", basic = \"reference\", target = \"Folder\", required = true, read_only = true, follows = true }";
    let text = sheet("", "", &[GOOD, second], PARENT_KIND);
    assert_eq!(refused(&text).0, Fault::FollowsTwice);
}

#[test]
fn follows_on_a_multiple_reference_is_refused() {
    let field = "{ name = \"folders\", basic = \"reference\", target = \"Folder\", required = true, read_only = true, follows = true, multiple = true, max = 2 }";
    assert_eq!(refused(&with(field)).0, Fault::MultipleUnsupported);
}

#[test]
fn a_kind_that_follows_itself_is_refused() {
    let field = "{ name = \"parent\", basic = \"reference\", target = \"Note\", required = true, read_only = true, follows = true }";
    assert_eq!(
        refused(&sheet("", "", &[field], "")),
        at(Fault::FollowsCycle, "kinds[0].field")
    );
}

#[test]
fn two_kinds_that_follow_each_other_are_refused() {
    let tail = "\n[[kinds]]\nkind = \"folders\"\nobject = \"Folder\"\nnames = \"title\"\nfield = [\n  { name = \"title\", basic = \"text\", required = true },\n  { name = \"note\", basic = \"reference\", target = \"Note\", required = true, read_only = true, follows = true },\n]\n";
    let field = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, read_only = true, follows = true }";
    assert_eq!(
        refused(&sheet("", "", &[field], tail)).0,
        Fault::FollowsCycle
    );
}
