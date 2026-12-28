//! The history keys of a field and of a part column (`since`, `default`, `was` with `renamed_in`, `retired_in`), the
//! intervals in which a name is held, and their refusals.

mod common;

use common::{at, refused, sheet, with_parts};
use fs_format_fsp::{Fault, Renamed, Scalar, parse_module};

fn first_kind(text: &str) -> fs_format_fsp::KindSource {
    parse_module(text).expect(text).kinds.remove(0)
}

fn field<'a>(kind: &'a fs_format_fsp::KindSource, name: &str) -> &'a fs_format_fsp::FieldData {
    kind.fields
        .iter()
        .find(|f| f.name == name)
        .expect("a field")
}

#[test]
fn a_field_history_is_read() {
    let kind = first_kind(&sheet(
        "",
        "version = 4",
        &[
            "{ name = \"plain\", basic = \"text\" }",
            "{ name = \"added\", basic = \"text\", since = 2 }",
            "{ name = \"must\", basic = \"integer\", required = true, since = 3, default = 7 }",
            "{ name = \"ratio\", basic = \"text\", required = true, since = 2, default = 0.5 }",
            "{ name = \"on\", basic = \"flag\", required = true, since = 2, default = true }",
            "{ name = \"kind\", basic = \"name\", required = true, since = 2, default = \"general\" }",
            "{ name = \"newer\", basic = \"text\", was = \"older\", renamed_in = 4 }",
            "{ name = \"gone\", basic = \"text\", since = 2, retired_in = 4 }",
        ],
        "",
    ));
    assert_eq!(field(&kind, "plain").history.since, 1);
    assert_eq!(field(&kind, "added").history.since, 2);
    assert_eq!(field(&kind, "must").history.default, Some(Scalar::Int(7)));
    assert_eq!(field(&kind, "on").history.default, Some(Scalar::Bool(true)));
    assert_eq!(
        field(&kind, "kind").history.default,
        Some(Scalar::Text("general".to_owned()))
    );
    let Some(Scalar::Real(ratio)) = field(&kind, "ratio").history.default.clone() else {
        panic!("a real default");
    };
    assert!((ratio.get() - 0.5).abs() < f64::EPSILON);
    assert_eq!(
        field(&kind, "newer").history.renamed,
        Some(Renamed {
            was: "older".to_owned(),
            in_version: 4
        })
    );
    assert_eq!(field(&kind, "gone").history.retired_in, Some(4));
}

#[test]
fn a_part_column_has_a_history_too() {
    let text = with_parts(
        "{ name = \"lines\", max = 5, field = [\
         { name = \"text\", basic = \"text\" },\
         { name = \"note\", basic = \"text\", since = 2 },\
         { name = \"label\", basic = \"text\", was = \"title\", renamed_in = 2 } ] }",
    );
    // A part of a kind of version 1 cannot name version 2.
    assert_eq!(
        refused(&text),
        at(
            Fault::HistoryVersionAbove,
            "kinds[0].part[0].field[1].since"
        )
    );
    let ok = sheet(
        "",
        "version = 2",
        &[],
        "part = [\n{ name = \"lines\", max = 5, field = [ { name = \"text\", basic = \"text\" }, { name = \"note\", basic = \"text\", since = 2 }, { name = \"label\", basic = \"text\", was = \"title\", renamed_in = 2 } ] }\n]\n",
    );
    let kind = first_kind(&ok);
    assert_eq!(kind.parts[0].fields[1].history.since, 2);
    assert_eq!(
        kind.parts[0].fields[2]
            .history
            .renamed
            .as_ref()
            .map(|r| r.in_version),
        Some(2)
    );
}

#[test]
fn history_refusals() {
    let kind_v2 = |field: &str| sheet("", "version = 2", &[field], "");
    let rows: [(&str, Fault, &str); 15] = [
        (
            "{ name = \"a\", basic = \"text\", since = 3 }",
            Fault::HistoryVersionAbove,
            "kinds[0].field[1].since",
        ),
        (
            "{ name = \"a\", basic = \"text\", since = 2, retired_in = 3 }",
            Fault::HistoryVersionAbove,
            "kinds[0].field[1].retired_in",
        ),
        (
            "{ name = \"a\", basic = \"text\", was = \"b\", renamed_in = 3 }",
            Fault::HistoryVersionAbove,
            "kinds[0].field[1].renamed_in",
        ),
        (
            "{ name = \"a\", basic = \"text\", was = \"title\", renamed_in = 2 }",
            Fault::WasCollides,
            "kinds[0].field[1].was",
        ),
        (
            "{ name = \"a\", basic = \"text\", was = \"b\" }",
            Fault::RenameIncomplete,
            "kinds[0].field[1].renamed_in",
        ),
        (
            "{ name = \"a\", basic = \"text\", renamed_in = 2 }",
            Fault::RenameIncomplete,
            "kinds[0].field[1].was",
        ),
        (
            "{ name = \"a\", basic = \"text\", since = 2, was = \"b\", renamed_in = 2 }",
            Fault::HistoryOrder,
            "kinds[0].field[1].renamed_in",
        ),
        (
            "{ name = \"a\", basic = \"text\", since = 2, retired_in = 2 }",
            Fault::HistoryOrder,
            "kinds[0].field[1].retired_in",
        ),
        (
            "{ name = \"a\", basic = \"text\", was = \"b\", renamed_in = 2, retired_in = 2 }",
            Fault::HistoryOrder,
            "kinds[0].field[1].retired_in",
        ),
        (
            "{ name = \"a\", basic = \"text\", since = 2, default = \"x\" }",
            Fault::DefaultWithoutRequired,
            "kinds[0].field[1].default",
        ),
        (
            "{ name = \"a\", basic = \"text\", required = true, default = \"x\" }",
            Fault::DefaultWithoutSince,
            "kinds[0].field[1].default",
        ),
        (
            "{ name = \"a\", basic = \"text\", since = 0 }",
            Fault::NumberOutOfRange,
            "kinds[0].field[1].since",
        ),
        (
            "{ name = \"a\", basic = \"text\", required = true, since = 2, default = [1] }",
            Fault::TypeWrong,
            "kinds[0].field[1].default",
        ),
        (
            "{ name = \"a\", basic = \"text\", was = \"Bad Name\", renamed_in = 2 }",
            Fault::NameInvalid,
            "kinds[0].field[1].was",
        ),
        (
            "{ name = \"a\", basic = \"text\", required = true, since = 2, default = nan }",
            Fault::NumberOutOfRange,
            "kinds[0].field[1].default",
        ),
    ];
    for (field, fault, place) in rows {
        assert_eq!(refused(&kind_v2(field)), at(fault, place), "{field}");
    }
    // A history key on a `multiple` field is refused: history is for fields and part columns.
    assert_eq!(
        refused(&sheet(
            "",
            "version = 2",
            &["{ name = \"tags\", basic = \"text\", multiple = true, max = 4, since = 2 }"],
            ""
        )),
        at(Fault::HistoryOnMultiple, "kinds[0].field[1].since")
    );
}

#[test]
fn names_are_held_over_intervals_of_versions() {
    // `old` is retired in 3; `new` joined in 3 and was `old` before its rename in 4: the intervals [1,3) and [3,4) do not
    // overlap, so the sheet is fine.
    let kind = first_kind(&sheet(
        "",
        "version = 4",
        &[
            "{ name = \"old\", basic = \"text\", retired_in = 3 }",
            "{ name = \"new\", basic = \"text\", since = 3, was = \"old\", renamed_in = 4 }",
        ],
        "",
    ));
    assert_eq!(kind.fields.len(), 3);
    // `x` is retired in 5 but `y` was `x` until 4: both are `x` below version 4.
    let overlap = sheet(
        "",
        "version = 5",
        &[
            "{ name = \"x\", basic = \"text\", retired_in = 5 }",
            "{ name = \"y\", basic = \"text\", was = \"x\", renamed_in = 4 }",
        ],
        "",
    );
    assert_eq!(
        refused(&overlap),
        at(Fault::WasCollides, "kinds[0].field[2].was")
    );
    // The retirement at the rename version still overlaps below it: refused too.
    let touching = sheet(
        "",
        "version = 3",
        &[
            "{ name = \"x\", basic = \"text\", retired_in = 3 }",
            "{ name = \"y\", basic = \"text\", was = \"x\", renamed_in = 3 }",
        ],
        "",
    );
    assert_eq!(
        refused(&touching),
        at(Fault::WasCollides, "kinds[0].field[2].was")
    );
    // Two fields with the same `was` over overlapping versions are refused.
    let same_was = sheet(
        "",
        "version = 3",
        &[
            "{ name = \"a\", basic = \"text\", was = \"q\", renamed_in = 2 }",
            "{ name = \"b\", basic = \"text\", was = \"q\", renamed_in = 3 }",
        ],
        "",
    );
    assert_eq!(
        refused(&same_was),
        at(Fault::WasCollides, "kinds[0].field[2].was")
    );
    // A `was` that is another field's current live name is refused (the old row of this file).
    assert_eq!(
        refused(&sheet(
            "",
            "version = 2",
            &["{ name = \"a\", basic = \"text\", was = \"title\", renamed_in = 2 }"],
            ""
        )),
        at(Fault::WasCollides, "kinds[0].field[1].was")
    );
}

#[test]
fn a_field_is_not_retired_before_its_rename() {
    // since 1, renamed in 3, retired in 2: no live name is left between.
    let text = sheet(
        "",
        "version = 3",
        &["{ name = \"a\", basic = \"text\", was = \"b\", renamed_in = 3, retired_in = 2 }"],
        "",
    );
    assert_eq!(
        refused(&text),
        at(Fault::HistoryOrder, "kinds[0].field[1].retired_in")
    );
    // Retired after the rename is fine.
    let ok = sheet(
        "",
        "version = 4",
        &["{ name = \"a\", basic = \"text\", was = \"b\", renamed_in = 3, retired_in = 4 }"],
        "",
    );
    assert!(parse_module(&ok).is_ok());
}
