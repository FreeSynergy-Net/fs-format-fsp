//! A tree root: a parentless member of its own kind. Only a kind that is a member of itself may leave its parent optional.

mod common;

use common::{FULL, RANK, TITLE, at, kind_block, refused, sheet_of};
use fs_format_fsp::{Fault, parse_module};

const OPTIONAL_PARENT: &str =
    "{ name = \"folder\", basic = \"reference\", target = \"Folder\", read_only = true }";

fn lines() -> String {
    FULL.replace("name-space = \"entries\"\n", "")
}

#[test]
fn a_self_member_kind_may_have_an_optional_parent() {
    let text = sheet_of(&[kind_block(
        "folders",
        "Folder",
        &lines(),
        &[TITLE, OPTIONAL_PARENT, RANK],
    )]);
    let member = parse_module(&text)
        .unwrap_or_else(|e| panic!("{e}"))
        .kinds
        .remove(0)
        .member
        .expect("member");
    assert_eq!(member.of, "Folder");
}

#[test]
fn a_member_of_another_kind_may_not_have_an_optional_parent() {
    let text = sheet_of(&[kind_block(
        "files",
        "File",
        &lines(),
        &[TITLE, OPTIONAL_PARENT, RANK],
    )]);
    assert_eq!(
        refused(&text),
        at(Fault::MemberParentNotRequired, "kinds[0].parent")
    );
}

#[test]
fn the_parent_of_a_self_member_is_read_only_always() {
    let writable = "{ name = \"folder\", basic = \"reference\", target = \"Folder\" }";
    let text = sheet_of(&[kind_block(
        "folders",
        "Folder",
        &lines(),
        &[TITLE, writable, RANK],
    )]);
    assert_eq!(
        refused(&text),
        at(Fault::MemberParentNotReadOnly, "kinds[0].parent")
    );
}
