//! The group form of `sees`: `sees = [{ group = "<field>", context = "<field>", at = "<field>" }]`. The record is seen by the effective members of the group that
//! its container names in a required, read-only reference; `context` is the record's reference to the container, `at` its date-time field.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, Sees, parse_module};

const CONTEXT: &str = "{ name = \"context\", basic = \"reference\", target = \"Conversation\", required = true, read_only = true }";
const SENT: &str = "{ name = \"sent\", basic = \"dateTime\" }";
const SEES: &str = "sees = [{ group = \"group\", context = \"context\", at = \"sent\" }]";

/// The container kind `Conversation` (a `group` reference to the kind `Participants`) and the group kind `Participants`.
fn tail(group_ref: &str, group_kind: &str) -> String {
    format!(
        "\n[[kinds]]\nkind = \"conversations\"\nobject = \"Conversation\"\nnames = \"title\"\nfield = [\n  {{ name = \"title\", basic = \"text\", required = true }},\n  {group_ref},\n]\n\n[[kinds]]\nkind = \"participants\"\nobject = \"Participants\"\nnames = \"title\"\n{group_kind}field = [\n  {{ name = \"title\", basic = \"text\", required = true }},\n  {{ name = \"origin\", basic = \"choice\", choices = [\"own\", \"mirrored\"] }},\n]\n"
    )
}

const GROUP_REF: &str = "{ name = \"group\", basic = \"reference\", target = \"Participants\", required = true, read_only = true }";
const GROUP_KIND: &str = "group = { origin = \"origin\", max_depth = 8 }\n";

fn message(sees: &str, fields: &[&str], tail: &str) -> String {
    sheet("", sees, fields, tail)
}

#[test]
fn a_record_is_seen_through_the_group_of_its_container() {
    let text = message(SEES, &[CONTEXT, SENT], &tail(GROUP_REF, GROUP_KIND));
    let parsed = parse_module(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        parsed.kinds[0].sees,
        Sees::Group {
            group: "group".to_owned(),
            context: Some("context".to_owned()),
            at: Some("sent".to_owned()),
        }
    );
}

#[test]
fn the_container_itself_needs_no_context() {
    let text = sheet(
        "",
        "sees = [{ group = \"group\" }]",
        &[GROUP_REF],
        &format!(
            "\n[[kinds]]\nkind = \"participants\"\nobject = \"Participants\"\nnames = \"title\"\n{GROUP_KIND}field = [\n  {{ name = \"title\", basic = \"text\", required = true }},\n  {{ name = \"origin\", basic = \"choice\", choices = [\"own\", \"mirrored\"] }},\n]\n"
        ),
    );
    let parsed = parse_module(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        parsed.kinds[0].sees,
        Sees::Group {
            group: "group".to_owned(),
            context: None,
            at: None,
        }
    );
}

#[test]
fn the_context_must_be_a_required_read_only_reference() {
    let open =
        "{ name = \"context\", basic = \"reference\", target = \"Conversation\", required = true }";
    assert_eq!(
        refused(&message(SEES, &[open, SENT], &tail(GROUP_REF, GROUP_KIND))),
        at(Fault::SeesGroupNotLocked, "kinds[0].sees[0].context")
    );
    let text = "{ name = \"context\", basic = \"text\" }";
    assert_eq!(
        refused(&message(SEES, &[text, SENT], &tail(GROUP_REF, GROUP_KIND))),
        at(Fault::SeesFieldTypeWrong, "kinds[0].sees[0].context")
    );
}

#[test]
fn at_must_be_a_date_time_field_of_the_record() {
    let wrong = "{ name = \"sent\", basic = \"text\" }";
    assert_eq!(
        refused(&message(
            SEES,
            &[CONTEXT, wrong],
            &tail(GROUP_REF, GROUP_KIND)
        )),
        at(Fault::SeesFieldTypeWrong, "kinds[0].sees[0].at")
    );
}

#[test]
fn the_group_reference_of_the_container_must_be_locked_and_point_at_a_group_kind() {
    let open =
        "{ name = \"group\", basic = \"reference\", target = \"Participants\", required = true }";
    assert_eq!(
        refused(&message(SEES, &[CONTEXT, SENT], &tail(open, GROUP_KIND))),
        at(Fault::SeesGroupNotLocked, "kinds[0].sees[0].group")
    );
    // the kind `Participants` owns no group
    assert_eq!(
        refused(&message(SEES, &[CONTEXT, SENT], &tail(GROUP_REF, ""))),
        at(Fault::SeesGroupTargetNotGroup, "kinds[0].sees[0].group")
    );
}

#[test]
fn the_group_reference_must_exist_in_the_container() {
    let other = "{ name = \"other\", basic = \"reference\", target = \"Participants\", required = true, read_only = true }";
    assert_eq!(
        refused(&message(SEES, &[CONTEXT, SENT], &tail(other, GROUP_KIND))),
        at(Fault::SheetEntryUnknown, "kinds[0].sees[0].group")
    );
}

#[test]
fn a_reference_target_spelled_by_the_sheet_key_is_refused_before_the_group_check() {
    // a reference names its target by the OBJECT name; the sheet key spelling `participants` never reaches the group lookup
    let by_key = "{ name = \"group\", basic = \"reference\", target = \"participants\", required = true, read_only = true }";
    let text = message(SEES, &[CONTEXT, SENT], &tail(by_key, ""));
    assert_eq!(
        refused(&text),
        at(Fault::NameInvalid, "kinds[1].field[1].target")
    );
}

#[test]
fn a_flag_named_group_fails_closed_as_a_wrong_type() {
    let flag = "{ name = \"group\", basic = \"flag\" }";
    let text = sheet("", "sees = [{ group = true }]", &[flag], "");
    assert_eq!(refused(&text).0, Fault::TypeWrong);
}
