//! `basic = "object"` with `object = "<Kind>"`: a value object of the object family, from the closed list the format names.

mod common;

use common::{at, refused, with_field, with_parts};
use fs_format_fsp::{FieldType, ObjectKind, parse_module};

fn field_type(text: &str) -> FieldType {
    parse_module(text)
        .unwrap_or_else(|e| panic!("{e}"))
        .kinds
        .remove(0)
        .fields
        .remove(1)
        .field_type
}

#[test]
fn a_kind_field_holds_a_place_or_bounds() {
    let place = with_field("{ name = \"where\", basic = \"object\", object = \"Place\" }");
    assert_eq!(field_type(&place), FieldType::Object(ObjectKind::Place));
    let bounds = with_field("{ name = \"area\", basic = \"object\", object = \"Bounds\" }");
    assert_eq!(field_type(&bounds), FieldType::Object(ObjectKind::Bounds));
}

#[test]
fn a_part_column_holds_an_object() {
    let part = "{ name = \"stops\", max = 8, field = [{ name = \"spot\", basic = \"object\", object = \"Place\" }] }";
    let parsed = parse_module(&with_parts(part)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        parsed.kinds[0].parts[0].fields[0].field_type,
        FieldType::Object(ObjectKind::Place)
    );
}

#[test]
fn an_object_kind_the_format_does_not_name_is_refused() {
    let text = with_field("{ name = \"where\", basic = \"object\", object = \"Planet\" }");
    assert_eq!(
        refused(&text),
        at(
            fs_format_fsp::Fault::ObjectUnknown,
            "kinds[0].field[1].object"
        )
    );
    let lower = with_field("{ name = \"where\", basic = \"object\", object = \"place\" }");
    assert_eq!(refused(&lower).0, fs_format_fsp::Fault::ObjectUnknown);
}

#[test]
fn an_object_field_without_its_kind_is_refused() {
    let text = with_field("{ name = \"where\", basic = \"object\" }");
    assert_eq!(refused(&text).0, fs_format_fsp::Fault::KeyMissing);
}

#[test]
fn object_on_a_field_that_is_no_object_is_refused() {
    let text = with_field("{ name = \"note\", basic = \"text\", object = \"Place\" }");
    assert_eq!(
        refused(&text),
        at(
            fs_format_fsp::Fault::ObjectMisplaced,
            "kinds[0].field[1].object"
        )
    );
}

#[test]
fn an_object_field_has_no_choices_and_no_target() {
    let choices = with_field(
        "{ name = \"where\", basic = \"object\", object = \"Place\", choices = [\"a\"] }",
    );
    assert_eq!(refused(&choices).0, fs_format_fsp::Fault::ChoicesMisplaced);
    let target = with_field(
        "{ name = \"where\", basic = \"object\", object = \"Place\", target = \"Folder\" }",
    );
    assert_eq!(refused(&target).0, fs_format_fsp::Fault::SheetEntryUnknown);
}

#[test]
fn an_object_field_is_not_unique() {
    let text =
        with_field("{ name = \"where\", basic = \"object\", object = \"Place\", unique = true }");
    assert_eq!(refused(&text).0, fs_format_fsp::Fault::FieldUniqueNotScalar);
}

#[test]
fn object_on_a_choice_field_is_refused_too() {
    let text = with_field(
        "{ name = \"state\", basic = \"choice\", choices = [\"a\"], object = \"Place\" }",
    );
    assert_eq!(
        refused(&text),
        at(
            fs_format_fsp::Fault::ObjectMisplaced,
            "kinds[0].field[1].object"
        )
    );
}
