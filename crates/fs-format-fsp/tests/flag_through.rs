//! `only_through`: a flag sight that reaches a neighbour only as the fields of a named projection.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, Sees, parse_module};

const FLAG: &str = "{ name = \"published\", basic = \"flag\", read_only = true }";
const WHO: &str = "{ name = \"who\", basic = \"text\", read_only = true, computed = \"actor\" }";
const THROUGH: &str = "sees = [{ published = true, only_through = \"names\" }]";

fn projection(kind: &str, fields: &str) -> String {
    format!(
        "[projections.names]\nwords = [\"notes.names.get\"]\nkinds = [{{ kind = \"{kind}\", fields = [{fields}] }}]\n"
    )
}

fn with(kind_lines: &str, tail: &str) -> String {
    sheet("", kind_lines, &[FLAG], tail)
}

#[test]
fn a_flag_sight_through_a_projection_is_read() {
    let text = with(THROUGH, &projection("notes", "\"title\""));
    let kind = &parse_module(&text).unwrap().kinds[0];
    assert_eq!(
        kind.sees,
        [Sees::FlagThrough {
            flag: "published".to_owned(),
            projection: "names".to_owned()
        }]
    );
    let plain = with(
        "sees = [{ published = true }]",
        &projection("notes", "\"title\""),
    );
    assert_eq!(
        parse_module(&plain).unwrap().kinds[0].sees,
        [Sees::Flag("published".to_owned())]
    );
}

#[test]
fn the_projection_must_exist_list_the_kind_and_hold_plain_fields() {
    assert_eq!(
        refused(&with(THROUGH, "")),
        at(Fault::FlagThroughProjection, "kinds[0].sees[0]")
    );
    assert_eq!(
        refused(&with(THROUGH, &projection("tasks", "\"title\""))),
        at(Fault::SheetEntryUnknown, "projections.names.kinds[0].kind")
    );
    let other = "[projections.other]\nwords = [\"notes.other.get\"]\nkinds = [{ kind = \"notes\", fields = [\"title\"] }]\n";
    assert_eq!(
        refused(&with(THROUGH, other)),
        at(Fault::FlagThroughProjection, "kinds[0].sees[0]")
    );
    let computed = projection("notes", "\"title\", \"who\"");
    let kind = format!("{THROUGH}\nword_written = [\"who\"]");
    assert_eq!(
        refused(&sheet("", &kind, &[FLAG, WHO], &computed)),
        at(Fault::FlagThroughProjection, "kinds[0].sees[0]")
    );
}

#[test]
fn the_key_stands_only_on_a_flag_entry_with_a_name() {
    let tail = projection("notes", "\"title\"");
    let bad_type = "sees = [{ published = true, only_through = 3 }]";
    assert_eq!(
        refused(&with(bad_type, &tail)),
        at(Fault::TypeWrong, "kinds[0].sees[0].only_through")
    );
    let bad_name = "sees = [{ published = true, only_through = \"Names\" }]";
    assert_eq!(refused(&with(bad_name, &tail)).0, Fault::NameInvalid);
    let not_flag = "sees = [{ by = \"self\", who = \"who\", only_through = \"names\" }]";
    assert!(parse_module(&with(not_flag, &tail)).is_err());
    let alone = "sees = [{ only_through = \"names\" }]";
    assert_eq!(refused(&with(alone, &tail)).0, Fault::SeesUnknown);
}
