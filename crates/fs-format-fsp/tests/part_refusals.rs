//! Every refusal of the `part` grammar: names, `max`, columns, `multiple`, `unique`, `names` and `one-of`.

mod common;

use common::{at, refused, sheet, with_parts};
use fs_format_fsp::{Fault, parse_module};

/// One part `p` (max 4) with the given columns and the extra part keys.
fn part(columns: &str, extra: &str) -> String {
    with_parts(&format!(
        "{{ name = \"p\", max = 4, {extra} field = [ {columns} ] }}"
    ))
}

fn assert_refused(text: &str, fault: Fault, place: &str) {
    assert_eq!(refused(text), at(fault, place), "{text}");
}

const TEXT: &str = "{ name = \"a\", basic = \"text\" }";
const FLOW: &str = "{ name = \"flow\", basic = \"choice\", choices = [\"go\", \"stop\"], required = true }, { name = \"to\", basic = \"text\" }";

#[test]
fn part_names_must_be_unique_not_reserved_and_not_a_field_name() {
    let twice = with_parts(&format!(
        "{{ name = \"p\", max = 1, field = [ {TEXT} ] }}, {{ name = \"p\", max = 1, field = [ {TEXT} ] }}"
    ));
    assert_refused(&twice, Fault::FieldNameTwice, "kinds[0].part[1].name");
    let as_field = with_parts(&format!(
        "{{ name = \"title\", max = 1, field = [ {TEXT} ] }}"
    ));
    assert_refused(&as_field, Fault::FieldNameTwice, "kinds[0].part[0].name");
    for name in ["id", "object", "position"] {
        let text = with_parts(&format!(
            "{{ name = \"{name}\", max = 1, field = [ {TEXT} ] }}"
        ));
        assert_refused(&text, Fault::FieldNameReserved, "kinds[0].part[0].name");
    }
    let column = part("{ name = \"position\", basic = \"text\" }", "");
    assert_refused(
        &column,
        Fault::FieldNameReserved,
        "kinds[0].part[0].field[0].name",
    );
    let columns = part(&format!("{TEXT}, {TEXT}"), "");
    assert_refused(
        &columns,
        Fault::FieldNameTwice,
        "kinds[0].part[0].field[1].name",
    );
}

#[test]
fn max_is_required_and_bounded_and_a_column_is_required() {
    for max in ["0", "1000000"] {
        let text = with_parts(&format!(
            "{{ name = \"p\", max = {max}, field = [ {TEXT} ] }}"
        ));
        assert_refused(&text, Fault::NumberOutOfRange, "kinds[0].part[0].max");
    }
    let none = with_parts(&format!("{{ name = \"p\", field = [ {TEXT} ] }}"));
    assert_refused(&none, Fault::KeyMissing, "kinds[0].part[0].max");
    let empty = with_parts("{ name = \"p\", max = 1, field = [] }");
    assert_refused(&empty, Fault::KeyMissing, "kinds[0].part[0].field");
    let absent = with_parts("{ name = \"p\", max = 1 }");
    assert_refused(&absent, Fault::KeyMissing, "kinds[0].part[0].field");
    let unknown = part(TEXT, "bogus = 1,");
    assert_refused(&unknown, Fault::KeyUnknown, "kinds[0].part[0].bogus");
}

#[test]
fn a_column_cannot_be_multiple() {
    let multiple = part("{ name = \"a\", basic = \"text\", multiple = true }", "");
    assert_refused(
        &multiple,
        Fault::MultipleUnsupported,
        "kinds[0].part[0].field[0].multiple",
    );
    let max = part("{ name = \"a\", basic = \"text\", max = 3 }", "");
    assert_refused(
        &max,
        Fault::MultipleUnsupported,
        "kinds[0].part[0].field[0].max",
    );
}

#[test]
fn unique_must_be_a_flag() {
    let text = part("{ name = \"a\", basic = \"text\", unique = \"yes\" }", "");
    assert_refused(&text, Fault::TypeWrong, "kinds[0].part[0].field[0].unique");
}

#[test]
fn names_must_point_at_another_unique_text_column() {
    let key = "{ name = \"key\", basic = \"text\", unique = true }";
    let naming =
        |target: &str| format!("{key}, {{ name = \"a\", basic = \"text\", names = \"{target}\" }}");
    let place = "kinds[0].part[0].field[1].names";
    assert_refused(
        &part(&naming("q.key"), ""),
        Fault::NamesTargetUnknown,
        place,
    );
    assert_refused(
        &part(&naming("p.nope"), ""),
        Fault::NamesTargetUnknown,
        place,
    );
    assert_refused(&part(&naming("nodot"), ""), Fault::NameInvalid, place);
    let itself = "{ name = \"a\", basic = \"text\", unique = true, names = \"p.a\" }";
    assert_refused(
        &part(itself, ""),
        Fault::NamesTargetUnknown,
        "kinds[0].part[0].field[0].names",
    );
    let loose = "{ name = \"key\", basic = \"text\" }, { name = \"a\", basic = \"text\", names = \"p.key\" }";
    assert_refused(&part(loose, ""), Fault::NamesTargetNotUnique, place);
    let number = "{ name = \"key\", basic = \"integer\", unique = true }, { name = \"a\", basic = \"text\", names = \"p.key\" }";
    assert_refused(&part(number, ""), Fault::NamesColumnNotText, place);
    let naming_number = "{ name = \"key\", basic = \"text\", unique = true }, { name = \"a\", basic = \"integer\", names = \"p.key\" }";
    assert_refused(&part(naming_number, ""), Fault::NamesColumnNotText, place);
    assert!(parse_module(&part(&naming("p.key"), "")).is_ok());
}

fn one_of(rule: &str) -> String {
    part(FLOW, &format!("one-of = {rule},"))
}

#[test]
fn one_of_select_must_be_an_enum_column() {
    let place = "kinds[0].part[0].one-of.select";
    let missing = one_of("{ groups = { go = [], stop = [] } }");
    assert_refused(&missing, Fault::KeyMissing, place);
    let no_groups = one_of("{ select = \"flow\" }");
    assert_refused(
        &no_groups,
        Fault::KeyMissing,
        "kinds[0].part[0].one-of.groups",
    );
    let unknown = one_of("{ select = \"nope\", groups = { go = [], stop = [] } }");
    assert_refused(&unknown, Fault::OneOfSelectUnknown, place);
    let not_enum = one_of("{ select = \"to\", groups = { go = [], stop = [] } }");
    assert_refused(&not_enum, Fault::OneOfSelectNotEnum, place);
}

#[test]
fn one_of_select_must_be_required_and_a_choice_may_be_named_select() {
    let optional = part(
        "{ name = \"flow\", basic = \"choice\", choices = [\"go\", \"stop\"] }",
        "one-of = { select = \"flow\", groups = { go = [], stop = [] } },",
    );
    assert_refused(
        &optional,
        Fault::OneOfSelectNotRequired,
        "kinds[0].part[0].one-of.select",
    );
    let named = part(
        "{ name = \"flow\", basic = \"choice\", choices = [\"select\", \"stop\"], required = true }",
        "one-of = { select = \"flow\", groups = { select = [], stop = [] } },",
    );
    assert!(parse_module(&named).is_ok());
}

#[test]
fn one_of_words_must_be_exactly_the_choices() {
    let unknown = one_of("{ select = \"flow\", groups = { go = [], stop = [], jump = [] } }");
    assert_refused(
        &unknown,
        Fault::OneOfWordUnknown,
        "kinds[0].part[0].one-of.groups.jump",
    );
    let missing = one_of("{ select = \"flow\", groups = { go = [] } }");
    assert_refused(
        &missing,
        Fault::OneOfWordMissing,
        "kinds[0].part[0].one-of.groups",
    );
    let wrong = one_of("{ select = \"flow\", groups = { go = \"to\", stop = [] } }");
    assert_refused(
        &wrong,
        Fault::TypeWrong,
        "kinds[0].part[0].one-of.groups.go",
    );
}

#[test]
fn one_of_columns_must_exist_not_be_the_select_and_not_be_required() {
    let place = "kinds[0].part[0].one-of.groups.go";
    let unknown = one_of("{ select = \"flow\", groups = { go = [\"nope\"], stop = [] } }");
    assert_refused(&unknown, Fault::OneOfColumnUnknown, place);
    let itself = one_of("{ select = \"flow\", groups = { go = [\"flow\"], stop = [] } }");
    assert_refused(&itself, Fault::OneOfColumnUnknown, place);
    let required = with_parts(
        "{ name = \"p\", max = 4, field = [ { name = \"flow\", basic = \"choice\", choices = [\"go\", \"stop\"], required = true }, { name = \"to\", basic = \"text\", required = true } ], one-of = { select = \"flow\", groups = { go = [\"to\"], stop = [] } } }",
    );
    assert_refused(&required, Fault::OneOfColumnRequired, place);
    assert!(
        parse_module(&one_of(
            "{ select = \"flow\", groups = { go = [\"to\"], stop = [] } }"
        ))
        .is_ok()
    );
}

#[test]
fn hostile_input_is_refused_without_a_panic() {
    for text in [
        "part = 1",
        "part = [1]",
        "part = [{ name = 1 }]",
        "part = [{ name = \"p\", max = \"x\" }]",
        "part = [{ name = \"p\", max = 1, field = [1] }]",
        "part = [{ name = \"p\", max = 1, field = [{ name = \"a\", basic = \"text\", names = 5 }] }]",
        "part = [{ name = \"p\", max = 1, field = [{ name = \"a\", basic = \"text\", names = \".\" }] }]",
        "part = [{ name = \"p\", max = 1, field = [{ name = \"a\", basic = \"text\", names = \"a.b.c\" }] }]",
        "part = [{ name = \"p\", max = 1, field = [{ name = \"a\", basic = \"text\" }], one-of = 3 }]",
    ] {
        assert!(parse_module(&sheet("", "", &[], text)).is_err(), "{text}");
    }
}
