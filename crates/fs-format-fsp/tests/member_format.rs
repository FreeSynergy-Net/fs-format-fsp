//! `format-role`: the field of a member kind that holds the path format of the root, and the name space word.

mod common;

use common::{FULL, PARENT, RANK, TITLE, at, member_sheet, refused};
use fs_format_fsp::{Fault, parse_module};

const FORMAT: &str = "{ name = \"layout\", basic = \"text\", required = true }";

fn lines(extra: &str) -> String {
    format!("{FULL}{extra}")
}

#[test]
fn a_required_text_field_is_the_format_role() {
    let sheet = parse_module(&member_sheet(
        &lines("format-role = \"layout\"\n"),
        &[TITLE, PARENT, RANK, FORMAT],
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    let member = sheet.kinds[0].member.as_ref().expect("member");
    assert_eq!(member.format_role.as_deref(), Some("layout"));
}

#[test]
fn a_choice_field_may_be_the_format_role() {
    let choice = "{ name = \"layout\", basic = \"choice\", required = true, choices = [\"posix\", \"windows\"] }";
    let sheet = parse_module(&member_sheet(
        &lines("format-role = \"layout\"\n"),
        &[TITLE, PARENT, RANK, choice],
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        sheet.kinds[0]
            .member
            .as_ref()
            .expect("member")
            .format_role
            .is_some()
    );
}

#[test]
fn no_format_role_key_is_none() {
    let sheet = parse_module(&member_sheet(FULL, &[TITLE, PARENT, RANK])).expect("parses");
    assert_eq!(
        sheet.kinds[0].member.as_ref().expect("member").format_role,
        None
    );
}

#[test]
fn a_format_role_that_names_no_field_is_refused() {
    let text = member_sheet(&lines("format-role = \"layout\"\n"), &[TITLE, PARENT, RANK]);
    assert_eq!(
        refused(&text),
        at(Fault::MemberFormatRoleMissing, "kinds[0].format-role")
    );
}

#[test]
fn a_format_role_that_is_not_required_text_name_or_choice_is_refused() {
    let optional = "{ name = \"layout\", basic = \"text\" }";
    let number = "{ name = \"layout\", basic = \"integer\", required = true }";
    for field in [optional, number] {
        let text = member_sheet(
            &lines("format-role = \"layout\"\n"),
            &[TITLE, PARENT, RANK, field],
        );
        assert_eq!(
            refused(&text),
            at(Fault::MemberFormatRoleType, "kinds[0].format-role"),
            "{field}"
        );
    }
}

#[test]
fn a_format_role_without_member_of_is_an_unknown_key() {
    let text = member_sheet("format-role = \"layout\"\n", &[TITLE, FORMAT]);
    assert_eq!(
        refused(&text),
        at(Fault::KeyUnknown, "kinds[0].format-role")
    );
}

#[test]
fn a_name_space_word_is_lower_case() {
    let text = member_sheet(
        &FULL.replace("\"entries\"", "\"Entries\""),
        &[TITLE, PARENT, RANK],
    );
    assert_eq!(refused(&text).0, Fault::NameInvalid);
}
