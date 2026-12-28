//! Parts with columns: `basic = "integer"`, the part of a kind with `max` and columns, `unique`, `names` and `one-of`.

mod common;

use common::{with_field, with_parts};
use fs_format_fsp::{FieldData, FieldType, KindSource, OneOf, parse_module};

fn kind(text: &str) -> KindSource {
    parse_module(text).expect(text).kinds.remove(0)
}

/// The record part of a package host: a required generation and a journalled time.
const WITHDRAW: &str = "{ name = \"withdraw\", max = 16, field = [\
{ name = \"generation\", basic = \"integer\", required = true },\
{ name = \"journalled\", basic = \"dateTime\" } ] }";

#[test]
fn integer_is_the_whole_number_type() {
    let found = kind(&with_field("{ name = \"count\", basic = \"integer\" }"));
    assert_eq!(found.fields[1].field_type, FieldType::Int);
}

#[test]
fn the_withdraw_part_has_two_columns() {
    let found = kind(&with_parts(WITHDRAW));
    let part = &found.parts[0];
    assert_eq!((part.name.as_str(), part.max), ("withdraw", 16));
    assert_eq!(
        part.fields,
        vec![
            FieldData::required("generation", FieldType::Int),
            FieldData::optional("journalled", FieldType::Utc),
        ]
    );
    assert!(part.one_of.is_none() && part.unique.is_empty() && part.names.is_empty());
}

#[test]
fn a_one_of_keeps_the_order_of_the_choices() {
    let text = with_parts(
        "{ name = \"steps\", max = 64, field = [
  { name = \"flow\", basic = \"choice\", choices = [\"continue\", \"end\", \"goto\"], required = true },
  { name = \"flowTarget\", basic = \"text\" } ],
  one-of = { select = \"flow\", groups = { goto = [\"flowTarget\"], continue = [], end = [] } } }",
    );
    let one_of = kind(&text).parts.remove(0).one_of.expect("one-of");
    let expected = OneOf {
        select: "flow".to_owned(),
        groups: vec![
            ("continue".to_owned(), vec![]),
            ("end".to_owned(), vec![]),
            ("goto".to_owned(), vec!["flow-target".to_owned()]),
        ],
    };
    assert_eq!(one_of, expected);
}

#[test]
fn a_reference_column_and_read_only_are_kept() {
    let text = with_parts(
        "{ name = \"links\", max = 4, field = [
  { name = \"other\", basic = \"reference\", target = \"Note\", read_only = true } ] }",
    );
    let part = &kind(&text).parts[0];
    assert_eq!(part.fields[0].field_type, FieldType::Ref);
    assert_eq!(part.refs, vec![("other".to_owned(), "Note".to_owned())]);
    assert_eq!(part.read_only, vec!["other".to_owned()]);
}

#[test]
fn unique_and_names_are_kept_and_the_multiple_field_still_works() {
    let text = with_parts(
        "{ name = \"slots\", max = 8, field = [
  { name = \"label\", basic = \"text\", unique = true },
  { name = \"parent\", basic = \"text\", names = \"slots.label\" } ] }",
    );
    let part = &kind(&text).parts[0];
    assert_eq!(part.unique, vec!["label".to_owned()]);
    assert_eq!(part.names[0].column, "parent");
    assert_eq!(
        (part.names[0].part.as_str(), part.names[0].target.as_str()),
        ("slots", "label")
    );
    let multiple = kind(&with_field(
        "{ name = \"tags\", basic = \"text\", multiple = true, max = 4 }",
    ));
    assert_eq!(multiple.parts[0].fields[0].name, "value");
    assert!(multiple.parts[0].one_of.is_none());
}

#[test]
fn a_names_may_point_into_another_part_of_the_kind() {
    let text = with_parts(
        "{ name = \"tracks\", max = 8, field = [ { name = \"key\", basic = \"text\", unique = true } ] },
{ name = \"cues\", max = 8, field = [ { name = \"track\", basic = \"text\", names = \"tracks.key\" } ] }",
    );
    assert_eq!(kind(&text).parts[1].names[0].part, "tracks");
}

#[test]
fn name_is_the_kebab_name_type_and_a_names_column_may_use_it() {
    let found = kind(&with_field("{ name = \"slug\", basic = \"name\" }"));
    assert_eq!(found.fields[1].field_type, FieldType::Name);
    let steps = kind(&with_parts(
        "{ name = \"step\", max = 8, field = [ \
{ name = \"step-id\", basic = \"name\", unique = true }, \
{ name = \"flow-target\", basic = \"name\", names = \"step.step-id\" } ] }",
    ));
    assert_eq!(steps.parts[0].names[0].target, "step-id");
    assert_eq!(steps.parts[0].fields[0].field_type, FieldType::Name);
}

#[test]
fn a_name_value_follows_the_one_kebab_rule_of_fs_core_value() {
    use fs_format_fsp::is_name_value;
    assert!(is_name_value(&"a".repeat(63)));
    assert!(!is_name_value(&"a".repeat(64)));
    for bad in ["", "Step", "step_1", "a--b", "-a", "a-", "1a", "a.b"] {
        assert!(!is_name_value(bad), "{bad:?}");
    }
}
