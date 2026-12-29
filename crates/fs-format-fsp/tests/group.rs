//! The kind key `group`: a kind owns a group kind as data. `origin` and `external` name existing fields (a choice of `own` and `mirrored`, a text),
//! `max_depth` is 1 to 64 (never clamped), and a group kind is no member kind and has no `follows` (it may extend other kinds).

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, GroupSpec, parse_module};

const ORIGIN: &str = "{ name = \"origin\", basic = \"choice\", choices = [\"own\", \"mirrored\"], read_only = true }";
const OUTSIDE: &str = "{ name = \"outside\", basic = \"text\", read_only = true }";
const GROUP: &str = "group = { origin = \"origin\", external = \"outside\", max_depth = 8 }";

fn with(group: &str, fields: &[&str]) -> String {
    sheet("", group, fields, "")
}

#[test]
fn a_kind_with_the_key_is_read_whole() {
    let parsed = parse_module(&with(GROUP, &[ORIGIN, OUTSIDE])).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        parsed.kinds[0].group,
        Some(GroupSpec {
            origin: "origin".to_owned(),
            external: Some("outside".to_owned()),
            max_depth: 8,
        })
    );
    let names: Vec<&str> = parsed.kinds[0]
        .fields
        .iter()
        .map(|f| f.name.as_str())
        .collect();
    assert_eq!(names, ["title", "origin", "outside"]);
}

#[test]
fn the_external_field_is_optional_and_a_kind_without_the_key_has_no_group() {
    let text = with("group = { origin = \"origin\", max_depth = 1 }", &[ORIGIN]);
    let parsed = parse_module(&text).unwrap_or_else(|e| panic!("{e}"));
    let group = parsed.kinds[0].group.clone().unwrap();
    assert_eq!((group.external, group.max_depth), (None, 1));
    let plain = parse_module(&with("", &[ORIGIN])).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(plain.kinds[0].group, None);
}

#[test]
fn the_depth_bounds_are_one_to_sixty_four_and_nothing_is_clamped() {
    for depth in ["1", "64"] {
        let group = format!("group = {{ origin = \"origin\", max_depth = {depth} }}");
        assert!(parse_module(&with(&group, &[ORIGIN])).is_ok(), "{depth}");
    }
    for depth in ["0", "65", "-1", "300"] {
        let group = format!("group = {{ origin = \"origin\", max_depth = {depth} }}");
        assert_eq!(
            refused(&with(&group, &[ORIGIN])),
            at(Fault::GroupDepthOutOfRange, "kinds[0].group.max_depth"),
            "{depth}"
        );
    }
}

#[test]
fn a_name_that_is_no_field_of_the_kind_is_refused() {
    let origin = "group = { origin = \"nowhere\", max_depth = 4 }";
    assert_eq!(
        refused(&with(origin, &[ORIGIN])),
        at(Fault::GroupFieldUnknown, "kinds[0].group.origin")
    );
    let external = "group = { origin = \"origin\", external = \"nowhere\", max_depth = 4 }";
    assert_eq!(
        refused(&with(external, &[ORIGIN])),
        at(Fault::GroupFieldUnknown, "kinds[0].group.external")
    );
}

#[test]
fn origin_must_be_a_choice_of_own_and_mirrored_and_external_a_text() {
    let wrong_type = "{ name = \"origin\", basic = \"text\" }";
    let group = "group = { origin = \"origin\", max_depth = 4 }";
    assert_eq!(
        refused(&with(group, &[wrong_type])),
        at(Fault::GroupOriginWrong, "kinds[0].group.origin")
    );
    let other_values = "{ name = \"origin\", basic = \"choice\", choices = [\"own\", \"copy\"] }";
    assert_eq!(
        refused(&with(group, &[other_values])),
        at(Fault::GroupOriginWrong, "kinds[0].group.origin")
    );
    let number = "{ name = \"outside\", basic = \"integer\" }";
    assert_eq!(
        refused(&with(GROUP, &[ORIGIN, number])),
        at(Fault::GroupExternalNotText, "kinds[0].group.external")
    );
}

#[test]
fn a_group_kind_cannot_follow_a_parent() {
    let parent = "\n[[kinds]]\nkind = \"folders\"\nobject = \"Folder\"\nnames = \"title\"\nfield = [\n  { name = \"title\", basic = \"text\", required = true },\n]\n";
    let follows = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, read_only = true, follows = true }";
    let text = sheet("", GROUP, &[ORIGIN, OUTSIDE, follows], parent);
    assert_eq!(
        refused(&text),
        at(Fault::GroupWithFollows, "kinds[0].group")
    );
}

#[test]
fn a_group_kind_may_extend_other_kinds() {
    let text = with(
        "extends = [\"Object\", \"Standard\", \"HumanOnly\"]\ngroup = { origin = \"origin\", max_depth = 4 }",
        &[ORIGIN],
    );
    let parsed = parse_module(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(parsed.kinds[0].extends.len(), 3);
    assert_eq!(parsed.kinds[0].group.as_ref().map(|g| g.max_depth), Some(4));
}

#[test]
fn the_refusals_have_their_own_code_words() {
    let words: Vec<&str> = [
        Fault::GroupDepthOutOfRange,
        Fault::GroupFieldUnknown,
        Fault::GroupOriginWrong,
        Fault::GroupExternalNotText,
        Fault::GroupWithMember,
        Fault::GroupWithFollows,
    ]
    .iter()
    .map(|f| f.code())
    .collect();
    assert_eq!(words.len(), 6);
    assert!(words.iter().all(|w| w.starts_with("group-")), "{words:?}");
}

#[test]
fn a_group_kind_cannot_be_a_member_kind() {
    let lines = format!(
        "{}{}\n",
        common::FULL,
        "group = { origin = \"origin\", max_depth = 4 }"
    );
    let text = common::member_sheet(
        &lines,
        &[common::TITLE, common::PARENT, common::RANK, ORIGIN],
    );
    assert_eq!(refused(&text), at(Fault::GroupWithMember, "kinds[0].group"));
}
