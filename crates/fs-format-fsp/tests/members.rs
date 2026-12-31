//! The member attributes of a kind: what a full member kind reads as, a folder tree, a shared name space, and a kind
//! without any member key.

mod common;

use common::{FULL, PARENT, RANK, TITLE, kind_block, member_sheet, sheet, sheet_of};
use fs_format_fsp::{CompareKey, Member, parse_module};

#[test]
fn a_full_member_kind_parses_to_the_member_value() {
    let sheet = parse_module(&member_sheet(FULL, &[TITLE, PARENT, RANK])).expect("parses");
    let expected = Member {
        of: "Folder".to_owned(),
        parent: "folder".to_owned(),
        name_role: "title".to_owned(),
        order_role: Some("rank".to_owned()),
        format_role: None,
        compare_key: CompareKey::Case,
        unique_in_parent: vec!["title".to_owned()],
        name_space: Some("entries".to_owned()),
    };
    assert_eq!(sheet.kinds[0].member, Some(expected));
}

#[test]
fn the_optional_keys_may_be_left_out() {
    let lines = "member-of = \"Folder\"\nparent = \"folder\"\nname-role = \"title\"\ncompare-key = \"root\"\n";
    let member = parse_module(&member_sheet(lines, &[TITLE, PARENT]))
        .expect("parses")
        .kinds
        .remove(0)
        .member
        .expect("member");
    assert_eq!(member.compare_key, CompareKey::Root);
    assert!(member.order_role.is_none() && member.name_space.is_none());
    assert_eq!(member.unique_in_parent, Vec::<String>::new());
}

#[test]
fn every_compare_key_word_reads() {
    for (word, key) in [
        ("exact", CompareKey::Exact),
        ("case", CompareKey::Case),
        ("root", CompareKey::Root),
    ] {
        let lines = format!(
            "member-of = \"Folder\"\nparent = \"folder\"\nname-role = \"title\"\ncompare-key = \"{word}\"\n"
        );
        let member = parse_module(&member_sheet(&lines, &[TITLE, PARENT]))
            .expect(word)
            .kinds
            .remove(0)
            .member
            .expect("member");
        assert_eq!((member.compare_key, key.word()), (key, word));
    }
}

#[test]
fn a_folder_kind_may_name_itself() {
    let folder = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, read_only = true }";
    let lines = FULL.replace("name-space = \"entries\"\n", "");
    let text = sheet_of(&[kind_block(
        "folders",
        "Folder",
        &lines,
        &[TITLE, folder, RANK],
    )]);
    let member = parse_module(&text).expect("parses").kinds.remove(0).member;
    assert_eq!(member.expect("member").of, "Folder");
}

#[test]
fn two_kinds_may_share_a_name_space() {
    let text = sheet_of(&[
        kind_block("files", "File", FULL, &[TITLE, PARENT, RANK]),
        kind_block("links", "Link", FULL, &[TITLE, PARENT, RANK]),
    ]);
    let sheet = parse_module(&text).expect("parses");
    let spaces: Vec<_> = sheet
        .kinds
        .iter()
        .map(|k| k.member.as_ref().and_then(|m| m.name_space.clone()))
        .collect();
    assert_eq!(spaces, vec![Some("entries".to_owned()); 2]);
}

#[test]
fn a_kind_alone_in_its_space_and_a_chain_between_kinds_are_fine() {
    let other = "{ name = \"folder\", basic = \"reference\", target = \"Item\", required = true, read_only = true }";
    let lines = FULL.replace("Folder", "Item");
    let text = sheet_of(&[
        kind_block("items", "Item", FULL, &[TITLE, PARENT, RANK]),
        kind_block(
            "subs",
            "Sub",
            &lines.replace("entries", "subs"),
            &[TITLE, other, RANK],
        ),
    ]);
    assert!(parse_module(&text).is_ok());
}

#[test]
fn a_kind_without_member_keys_has_no_member() {
    let found = parse_module(&sheet("", "", &[], "")).expect("parses");
    assert!(found.kinds[0].member.is_none());
}
