//! The fixed choices of a command param (`choices = [{ label, value }]`): read in order, bounded, strict.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, MAX_CHOICES, ParamChoice, parse_module};

fn with_choices(choices: &str) -> String {
    let command = format!(
        "\n[[commands]]\ncapability = \"note.list\"\nobject = \"Note\"\nactivity = \"List\"\naccess = \"read\"\n\n[[commands.params]]\npath = \"sort\"\ntype = \"choice\"\n{choices}\n"
    );
    sheet("", "", &[], &command)
}

#[test]
fn the_choices_of_a_param_are_read_in_the_order_written() {
    let text = with_choices(
        "choices = [{ label = \"note.sort.name\", value = \"name\" }, { label = \"note.sort.newest\", value = \"newest\" }]",
    );
    let module = parse_module(&text).expect("a sheet with choices reads");
    let choices = &module.commands[0].params[0].choices;
    assert_eq!(
        choices,
        &[
            ParamChoice {
                label: "note.sort.name".into(),
                value: "name".into()
            },
            ParamChoice {
                label: "note.sort.newest".into(),
                value: "newest".into()
            },
        ]
    );
}

#[test]
fn a_param_without_choices_has_none() {
    let module = parse_module(&with_choices("")).expect("reads");
    assert_eq!(module.commands[0].params[0].choices, []);
}

#[test]
fn a_choice_is_a_label_and_a_value_and_nothing_else() {
    for bad in [
        "choices = [{ label = \"note.sort.name\" }]",
        "choices = [{ value = \"name\" }]",
        "choices = [{ label = \"note.sort.name\", value = \"name\", extra = \"x\" }]",
        "choices = [\"name\"]",
        "choices = [{ label = \"note.sort.name\", value = \"Not A Word\" }]",
    ] {
        assert!(
            parse_module(&with_choices(bad)).is_err(),
            "{bad} must be refused"
        );
    }
}

#[test]
fn too_many_choices_are_refused() {
    let many: Vec<String> = (0..=MAX_CHOICES)
        .map(|n| format!("{{ label = \"note.sort.k{n}\", value = \"v{n}\" }}"))
        .collect();
    let text = with_choices(&format!("choices = [{}]", many.join(", ")));
    assert_eq!(
        refused(&text),
        at(Fault::TooMany, "commands[0].params[0].choices")
    );
}

#[test]
fn a_repeated_value_or_label_is_refused() {
    for bad in [
        "choices = [{ label = \"note.sort.a\", value = \"name\" }, { label = \"note.sort.b\", value = \"name\" }]",
        "choices = [{ label = \"note.sort.a\", value = \"name\" }, { label = \"note.sort.a\", value = \"newest\" }]",
    ] {
        assert_eq!(
            refused(&with_choices(bad)),
            at(Fault::ChoiceTwice, "commands[0].params[0].choices[1]"),
            "{bad}"
        );
    }
}
