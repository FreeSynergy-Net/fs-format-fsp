//! The fields of a kind: kebab collisions, the closed `basic` map (`mediaType` refused), choices, parts and the entries
//! that must name a fitting field; every refusal one row.

mod common;

use common::{at, refused, sheet, with_field, with_kind};
use fs_format_fsp::{Fault, FieldType, parse_module};

fn first_kind(text: &str) -> fs_format_fsp::KindSource {
    parse_module(text).expect(text).kinds.remove(0)
}

#[test]
fn two_source_names_that_give_one_kebab_name_are_refused() {
    let rows = [
        [
            "{ name = \"joinedAt\", basic = \"dateTime\" }",
            "{ name = \"joined-at\", basic = \"dateTime\" }",
        ],
        [
            "{ name = \"joinedAt\", basic = \"dateTime\" }",
            "{ name = \"joined_at\", basic = \"dateTime\" }",
        ],
        [
            "{ name = \"joinedAt\", basic = \"dateTime\" }",
            "{ name = \"joinedAt\", basic = \"text\" }",
        ],
        [
            "{ name = \"tagList\", basic = \"text\", multiple = true, max = 4 }",
            "{ name = \"tag-list\", basic = \"text\" }",
        ],
    ];
    for fields in rows {
        assert_eq!(
            refused(&sheet("", "", &fields, "")),
            at(Fault::FieldNameTwice, "kinds[0].field[2].name")
        );
    }
    let title = with_field("{ name = \"Title\", basic = \"text\" }");
    assert_eq!(
        refused(&title),
        at(Fault::NameInvalid, "kinds[0].field[1].name")
    );
    let doubled = with_field("{ name = \"joined-At\", basic = \"text\" }");
    assert_eq!(
        refused(&doubled),
        at(Fault::NameInvalid, "kinds[0].field[1].name")
    );
}

#[test]
fn a_field_name_the_host_adds_itself_is_refused() {
    let id = with_field("{ name = \"id\", basic = \"text\" }");
    assert_eq!(
        refused(&id),
        at(Fault::FieldNameReserved, "kinds[0].field[1].name")
    );
}

#[test]
fn media_type_and_every_unmapped_basic_word_are_refused_never_text() {
    for word in ["mediaType", "duration", "Text", ""] {
        let text = with_field(&format!("{{ name = \"a\", basic = \"{word}\" }}"));
        assert_eq!(
            refused(&text),
            at(Fault::BasicUnknown, "kinds[0].field[1].basic"),
            "{word}"
        );
    }
}

#[test]
fn the_basic_words_map_onto_the_closed_field_types() {
    let kind = first_kind(&sheet(
        "",
        "",
        &[
            "{ name = \"note\", basic = \"multilineText\", required = true }",
            "{ name = \"due\", basic = \"dateTime\" }",
            "{ name = \"done\", basic = \"flag\" }",
            "{ name = \"state\", basic = \"choice\", choices = [\"open\", \"closed\"] }",
            "{ name = \"parent\", basic = \"reference\", target = \"Note\", read_only = true }",
        ],
        "",
    ));
    let types: Vec<_> = kind.fields.iter().map(|f| f.field_type.clone()).collect();
    let state = FieldType::Enum(vec!["open".to_owned(), "closed".to_owned()]);
    assert_eq!(
        types,
        [
            FieldType::Text,
            FieldType::FreeText,
            FieldType::Utc,
            FieldType::Bool,
            state,
            FieldType::Ref
        ]
    );
    assert!(kind.fields[1].required && !kind.fields[0].required);
    assert_eq!(kind.refs, [("parent".to_owned(), "Note".to_owned())]);
    assert_eq!(kind.read_only, ["parent"]);
}

#[test]
fn choices_are_refused_when_missing_misplaced_or_twice() {
    let missing = with_field("{ name = \"a\", basic = \"choice\" }");
    assert_eq!(
        refused(&missing),
        at(Fault::ChoicesMissing, "kinds[0].field[1].choices")
    );
    let misplaced = with_field("{ name = \"a\", basic = \"text\", choices = [\"x\"] }");
    assert_eq!(
        refused(&misplaced),
        at(Fault::ChoicesMisplaced, "kinds[0].field[1].choices")
    );
    let twice = with_field("{ name = \"a\", basic = \"choice\", choices = [\"x\", \"x\"] }");
    assert_eq!(
        refused(&twice),
        at(Fault::ChoiceTwice, "kinds[0].field[1].choices")
    );
    let quote = with_field("{ name = \"a\", basic = \"choice\", choices = [\"x'y\"] }");
    assert_eq!(
        refused(&quote),
        at(Fault::NameInvalid, "kinds[0].field[1].choices")
    );
}

#[test]
fn a_multiple_field_is_a_part_and_needs_max() {
    let kind = first_kind(&with_field(
        "{ name = \"tags\", basic = \"text\", multiple = true, max = 32 }",
    ));
    assert_eq!(
        (kind.parts[0].name.as_str(), kind.parts[0].max),
        ("tags", 32)
    );
    assert_eq!(kind.parts[0].fields[0].name, "value");
    let without = with_field("{ name = \"tags\", basic = \"text\", multiple = true }");
    assert_eq!(
        refused(&without),
        at(Fault::MultipleWithoutMax, "kinds[0].field[1].max")
    );
    let over = with_field("{ name = \"tags\", basic = \"text\", multiple = true, max = 5000 }");
    assert_eq!(
        refused(&over),
        at(Fault::NumberOutOfRange, "kinds[0].field[1].max")
    );
    for field in [
        "{ name = \"t\", basic = \"reference\", target = \"Note\", multiple = true, max = 2 }",
        "{ name = \"t\", basic = \"text\", read_only = true, multiple = true, max = 2 }",
        "{ name = \"t\", basic = \"text\", required = true, multiple = true, max = 2 }",
    ] {
        assert_eq!(
            refused(&with_field(field)),
            at(Fault::MultipleUnsupported, "kinds[0].field[1].multiple")
        );
    }
    let max_alone = with_field("{ name = \"t\", basic = \"text\", max = 2 }");
    assert_eq!(
        refused(&max_alone),
        at(Fault::MultipleUnsupported, "kinds[0].field[1].max")
    );
}

#[test]
fn entries_naming_no_fitting_field_are_refused() {
    let no_target = with_field("{ name = \"r\", basic = \"reference\" }");
    assert_eq!(
        refused(&no_target),
        at(Fault::SheetEntryUnknown, "kinds[0].field[1].target")
    );
    let target_on_text = with_field("{ name = \"r\", basic = \"text\", target = \"Note\" }");
    assert_eq!(
        refused(&target_on_text),
        at(Fault::SheetEntryUnknown, "kinds[0].field[1].target")
    );
    let title = sheet("", "", &[], "").replace("names = \"title\"", "names = \"heading\"");
    assert_eq!(
        refused(&title),
        at(Fault::SheetEntryUnknown, "kinds[0].names")
    );
    let part_title = sheet(
        "",
        "",
        &["{ name = \"tags\", basic = \"text\", multiple = true, max = 2 }"],
        "",
    )
    .replace("names = \"title\"", "names = \"tags\"");
    assert_eq!(
        refused(&part_title),
        at(Fault::SheetEntryUnknown, "kinds[0].names")
    );
    let via = with_kind("sees = [{ via = \"title\" }]");
    assert_eq!(
        refused(&via),
        at(Fault::SheetEntryUnknown, "kinds[0].sees[0].via")
    );
    let flag = with_kind("sees = [{ published = true }]");
    assert_eq!(
        refused(&flag),
        at(Fault::SheetEntryUnknown, "kinds[0].sees[0].published")
    );
    let projection = |fields: &str, kind: &str| {
        sheet(
            "",
            "",
            &[],
            &format!(
                "[projections.names]\nwords = [\"notes.names.get\"]\nkinds = [{{ kind = \"{kind}\", fields = [{fields}] }}]\n"
            ),
        )
    };
    assert!(parse_module(&projection("\"title\"", "notes")).is_ok());
    assert_eq!(
        refused(&projection("\"heading\"", "notes")),
        at(
            Fault::SheetEntryUnknown,
            "projections.names.kinds[0].fields"
        )
    );
    assert_eq!(
        refused(&projection("\"title\"", "tasks")),
        at(Fault::SheetEntryUnknown, "projections.names.kinds[0].kind")
    );
}

#[test]
fn a_kind_that_extends_takes_its_title_from_its_parent_and_a_kind_that_does_not_must_declare_it() {
    // `heading` is no field of this kind: with `extends` the host checks the name after it has resolved the parent.
    let inherited = sheet("", "extends = [\"Parent\"]", &[], "")
        .replace("names = \"title\"", "names = \"heading\"");
    let parsed = parse_module(&inherited).expect("a title that a parent may supply");
    assert_eq!(parsed.kinds[0].title, "heading");
    // Without `extends` the title must be a field of the kind itself.
    let alone = sheet("", "", &[], "").replace("names = \"title\"", "names = \"heading\"");
    assert_eq!(
        refused(&alone),
        at(Fault::SheetEntryUnknown, "kinds[0].names")
    );
}
