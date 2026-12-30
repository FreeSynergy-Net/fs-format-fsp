//! `unique = true` on a field of a plain kind: the host keeps one live record per value. The reader accepts it on a single text, name,
//! choice, integer or reference field and refuses it on a `multiple` field and on every other type (`field-unique-not-scalar`).

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, parse_module};

const FOLDER_KIND: &str = "\n[[kinds]]\nkind = \"folders\"\nobject = \"Folder\"\nnames = \"title\"\nfield = [\n  { name = \"title\", basic = \"text\", required = true },\n]\n";

fn with(field: &str) -> String {
    sheet("", "", &[field], FOLDER_KIND)
}

#[test]
fn a_single_scalar_field_may_be_unique() {
    for field in [
        "{ name = \"slug\", basic = \"text\", unique = true }",
        "{ name = \"slug\", basic = \"name\", unique = true }",
        "{ name = \"slug\", basic = \"choice\", choices = [\"a\", \"b\"], unique = true }",
        "{ name = \"slug\", basic = \"integer\", unique = true }",
        "{ name = \"slug\", basic = \"reference\", target = \"Folder\", unique = true }",
        "{ name = \"slug\", basic = \"text\", required = true, read_only = true, unique = true }",
    ] {
        let parsed = parse_module(&with(field)).unwrap_or_else(|e| panic!("{field}: {e}"));
        assert_eq!(parsed.kinds[0].unique, ["slug"], "{field}");
        assert!(parsed.kinds[1].unique.is_empty(), "{field}");
    }
}

#[test]
fn a_kind_without_the_key_has_no_unique_field() {
    let parsed = parse_module(&with("{ name = \"slug\", basic = \"text\" }"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(parsed.kinds[0].unique, [] as [String; 0]);
    let off = parse_module(&with(
        "{ name = \"slug\", basic = \"text\", unique = false }",
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(off.kinds[0].unique, [] as [String; 0]);
}

#[test]
fn two_unique_fields_are_both_carried_in_the_order_of_the_sheet() {
    let text = sheet(
        "",
        "",
        &[
            "{ name = \"slug\", basic = \"text\", unique = true }",
            "{ name = \"code\", basic = \"integer\", unique = true }",
        ],
        "",
    );
    let parsed = parse_module(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(parsed.kinds[0].unique, ["slug", "code"]);
}

#[test]
fn a_multiple_field_cannot_be_unique() {
    let field = "{ name = \"tags\", basic = \"text\", multiple = true, max = 3, unique = true }";
    assert_eq!(
        refused(&with(field)),
        at(Fault::FieldUniqueNotScalar, "kinds[0].field[1].unique")
    );
}

#[test]
fn a_field_that_is_no_scalar_key_cannot_be_unique() {
    for basic in ["multilineText", "dateTime", "date", "localDateTime", "flag"] {
        let field = format!("{{ name = \"slug\", basic = \"{basic}\", unique = true }}");
        assert_eq!(
            refused(&with(&field)),
            at(Fault::FieldUniqueNotScalar, "kinds[0].field[1].unique"),
            "{basic}"
        );
    }
}

#[test]
fn the_refusal_has_its_own_word() {
    assert_eq!(
        Fault::FieldUniqueNotScalar.code(),
        "field-unique-not-scalar"
    );
}

#[test]
fn a_kind_sheet_with_the_key_is_read_whole() {
    let text = sheet(
        "",
        "",
        &[
            "{ name = \"feature\", basic = \"text\", required = true, unique = true }",
            "{ name = \"state\", basic = \"choice\", choices = [\"open\", \"done\"] }",
        ],
        FOLDER_KIND,
    );
    let parsed = parse_module(&text).unwrap_or_else(|e| panic!("{e}"));
    let kind = &parsed.kinds[0];
    let names: Vec<&str> = kind.fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["title", "feature", "state"]);
    assert!(kind.fields[1].required);
    assert_eq!(kind.unique, ["feature"]);
    assert_eq!(kind.read_only, [] as [String; 0]);
}
