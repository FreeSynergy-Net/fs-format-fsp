//! The table kind keys: `date` and `localDateTime`, the kind `version` and `ordered_in`, and a part's `native_only`.

mod common;

use common::{at, refused, sheet, with_field, with_kind, with_parts};
use fs_format_fsp::{Fault, FieldType, KIND_VERSION, parse_module};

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
fn date_and_local_date_time_are_field_types() {
    let kind = first_kind(&sheet(
        "",
        "",
        &[
            "{ name = \"day\", basic = \"date\" }",
            "{ name = \"opens\", basic = \"localDateTime\", required = true }",
        ],
        "",
    ));
    assert_eq!(field(&kind, "day").field_type, FieldType::Date);
    assert_eq!(field(&kind, "opens").field_type, FieldType::Local);
    // A blob is no basic type of a sheet: it stays unknown.
    assert_eq!(
        refused(&with_field("{ name = \"scan\", basic = \"blob\" }")),
        at(Fault::BasicUnknown, "kinds[0].field[1].basic")
    );
}

#[test]
fn the_kind_version_and_the_container_of_a_hand_order() {
    let plain = first_kind(&with_kind(""));
    assert_eq!(plain.version, KIND_VERSION);
    assert_eq!(plain.ordered_in, None);
    let kind = first_kind(&with_kind("version = 3\nordered_in = \"Folder\""));
    assert_eq!(kind.version, 3);
    assert_eq!(kind.ordered_in.as_deref(), Some("Folder"));
    for bad in ["version = 0", "version = -1", "version = 4294967296"] {
        assert_eq!(
            refused(&with_kind(bad)),
            at(Fault::NumberOutOfRange, "kinds[0].version")
        );
    }
    assert_eq!(
        refused(&with_kind("version = \"2\"")),
        at(Fault::TypeWrong, "kinds[0].version")
    );
    assert_eq!(
        refused(&with_kind("ordered_in = \"not a kind\"")),
        at(Fault::NameInvalid, "kinds[0].ordered_in")
    );
}

#[test]
fn a_part_may_be_native_only() {
    let part = |extra: &str| {
        with_parts(&format!(
            "{{ name = \"lines\", max = 5, {extra} field = [ {{ name = \"text\", basic = \"text\" }} ] }}"
        ))
    };
    assert!(!first_kind(&part("")).parts[0].native_only);
    assert!(first_kind(&part("native_only = true,")).parts[0].native_only);
    assert!(!first_kind(&part("native_only = false,")).parts[0].native_only);
    assert_eq!(
        refused(&part("native_only = \"yes\",")),
        at(Fault::TypeWrong, "kinds[0].part[0].native_only")
    );
    // A `multiple` field is a part the generic words write: it has no such key.
    assert_eq!(
        refused(&with_field(
            "{ name = \"tags\", basic = \"text\", multiple = true, max = 4, native_only = true }"
        )),
        at(Fault::KeyUnknown, "kinds[0].field[1].native_only")
    );
}
