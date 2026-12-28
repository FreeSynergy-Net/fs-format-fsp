//! Every refusal of the member attributes of a kind, one row each.

mod common;

use common::{FULL, PARENT, RANK, TITLE, at, kind_block, member_sheet, refused, sheet_of};
use fs_format_fsp::Fault;

fn assert_refused(text: &str, fault: Fault, place: &str) {
    assert_eq!(refused(text), at(fault, place), "{text}");
}

/// The full member kind with `from` in its key lines replaced by `to`.
fn changed(from: &str, to: &str) -> String {
    member_sheet(&FULL.replace(from, to), &[TITLE, PARENT, RANK])
}

fn without(line: &str) -> String {
    changed(line, "")
}

fn with_fields(fields: &[&str]) -> String {
    member_sheet(FULL, fields)
}

#[test]
fn compare_key_is_required_and_closed() {
    let place = "kinds[0].compare-key";
    let missing = without("compare-key = \"case\"\n");
    assert_refused(&missing, Fault::CompareKeyMissing, place);
    assert_refused(
        &changed("\"case\"", "\"fold\""),
        Fault::CompareKeyUnknown,
        place,
    );
}

#[test]
fn the_parent_is_a_required_read_only_reference_to_the_container() {
    let place = "kinds[0].parent";
    let missing = without("parent = \"folder\"\n");
    assert_refused(&missing, Fault::MemberOfWithoutParent, "kinds[0].member-of");
    let alone = member_sheet("parent = \"folder\"\n", &[TITLE, PARENT]);
    assert_refused(&alone, Fault::ParentWithoutMemberOf, place);
    let text = changed("parent = \"folder\"", "parent = \"title\"");
    assert_refused(&text, Fault::MemberParentNotReference, place);
    let other = PARENT.replace("\"Folder\"", "\"Other\"");
    let target = with_fields(&[TITLE, &other, RANK]);
    assert_refused(&target, Fault::MemberParentTargetDiffers, place);
    let optional = PARENT.replace(" required = true,", "");
    let required = with_fields(&[TITLE, &optional, RANK]);
    assert_refused(&required, Fault::MemberParentNotRequired, place);
    let writable = PARENT.replace(", read_only = true", "");
    let read_only = with_fields(&[TITLE, &writable, RANK]);
    assert_refused(&read_only, Fault::MemberParentNotReadOnly, place);
}

#[test]
fn the_name_role_is_a_required_text_or_name_field() {
    let place = "kinds[0].name-role";
    let missing = without("name-role = \"title\"\n");
    assert_refused(&missing, Fault::MemberNameRoleMissing, place);
    let unknown = changed("name-role = \"title\"", "name-role = \"nope\"");
    assert_refused(&unknown, Fault::MemberNameRoleMissing, place);
    let integer = changed("name-role = \"title\"", "name-role = \"rank\"");
    assert_refused(&integer, Fault::MemberNameRoleType, place);
    let optional = TITLE.replace(", required = true", "");
    let not_required = with_fields(&[&optional, PARENT, RANK]);
    assert_refused(&not_required, Fault::MemberNameRoleType, place);
}

#[test]
fn the_order_role_is_an_integer_field() {
    let text = changed("order-role = \"rank\"", "order-role = \"title\"");
    assert_refused(&text, Fault::MemberOrderRoleType, "kinds[0].order-role");
}

#[test]
fn unique_in_parent_lists_fields_of_the_kind() {
    let place = "kinds[0].unique-in-parent";
    let unknown = changed("[\"title\"]", "[\"nope\"]");
    assert_refused(&unknown, Fault::UniqueInParentUnknown, place);
    assert_refused(
        &changed("[\"title\"]", "[]"),
        Fault::UniqueInParentEmpty,
        place,
    );
    let alone = member_sheet("unique-in-parent = [\"title\"]\n", &[TITLE]);
    assert_refused(&alone, Fault::UniqueInParentWithoutMember, place);
}

#[test]
fn a_name_space_needs_member_of() {
    let text = member_sheet("name-space = \"entries\"\n", &[TITLE]);
    assert_refused(&text, Fault::NameSpaceWithoutMember, "kinds[0].name-space");
}

/// Two kinds in the space `entries`, the second one with `lines` and `fields`.
fn two(lines: &str, fields: &[&str]) -> String {
    sheet_of(&[
        kind_block("files", "File", FULL, &[TITLE, PARENT, RANK]),
        kind_block("links", "Link", lines, fields),
    ])
}

#[test]
fn kinds_of_one_name_space_agree() {
    let place = "kinds[1].name-space";
    let other = PARENT.replace("\"Folder\"", "\"Other\"");
    let lines = FULL.replace("Folder", "Other");
    let container = two(&lines, &[TITLE, &other, RANK]);
    assert_refused(&container, Fault::NameSpaceMemberOfDiffers, place);
    let key = two(&FULL.replace("case", "exact"), &[TITLE, PARENT, RANK]);
    assert_refused(&key, Fault::NameSpaceCompareKeyDiffers, place);
    let unique = two(
        &FULL.replace("[\"title\"]", "[\"title\", \"rank\"]"),
        &[TITLE, PARENT, RANK],
    );
    assert_refused(&unique, Fault::NameSpaceUniqueDiffers, place);
    let name = TITLE.replace("text", "name");
    let role = two(FULL, &[&name, PARENT, RANK]);
    assert_refused(&role, Fault::NameSpaceNameRoleDiffers, place);
}

#[test]
fn member_of_between_different_kinds_may_not_close_a_cycle() {
    let item_parent = PARENT.replace("\"Folder\"", "\"Item\"");
    let item_lines = FULL.replace("Folder", "Item").replace("entries", "a");
    let text = sheet_of(&[
        kind_block(
            "items",
            "Item",
            &FULL.replace("entries", "b"),
            &[TITLE, PARENT, RANK],
        ),
        kind_block(
            "folders",
            "Folder",
            &item_lines,
            &[TITLE, &item_parent, RANK],
        ),
    ]);
    assert_refused(&text, Fault::MemberOfCycle, "kinds[0].member-of");
}

#[test]
fn member_keys_without_member_of_are_refused() {
    for line in [
        "name-role = \"title\"",
        "order-role = \"title\"",
        "compare-key = \"case\"",
    ] {
        let text = member_sheet(&format!("{line}\n"), &[TITLE]);
        let key = line.split(' ').next().expect("key");
        assert_refused(&text, Fault::KeyUnknown, &format!("kinds[0].{key}"));
    }
}
