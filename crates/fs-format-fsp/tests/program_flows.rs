//! The `[[flow]]` entries of a program file: name, description file below `flows/`, and the existence check the installer asks.

use fs_format_fsp::{Fault, parse_program as parse};

const BASE: &str = "format = \"fsp/1\"\nrole = \"program\"\n[program]\nname = \"contacts\"\nversion = \"0.1.0\"\ntitle = \"t\"\nicon = \"i\"\n[[frontend]]\nname = \"list\"\ndescription = \"forms/list.toml\"\nstart = true\n";

fn with(flows: &str) -> String {
    format!("{BASE}{flows}")
}

fn fault(text: &str) -> (Fault, String) {
    let error = parse(text).expect_err(text);
    (error.fault(), error.place().to_owned())
}

const TWO: &str = "[[flow]]\nname = \"new-contact\"\ndescription = \"flows/new-contact.toml\"\n[[flow]]\nname = \"change-field\"\ndescription = \"flows/change-field.toml\"\n";

#[test]
fn flows_are_read_in_file_order() {
    let file = parse(&with(TWO)).expect("reads");
    let names: Vec<_> = file.flows().iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["new-contact", "change-field"]);
    assert_eq!(
        file.flows()[0].description.as_str(),
        "flows/new-contact.toml"
    );
}

#[test]
fn a_program_without_flows_has_none() {
    assert_eq!(parse(BASE).expect("reads").flows(), []);
}

#[test]
fn a_flow_name_stands_once() {
    let twice = "[[flow]]\nname = \"a\"\ndescription = \"flows/a.toml\"\n[[flow]]\nname = \"a\"\ndescription = \"flows/b.toml\"\n";
    assert_eq!(fault(&with(twice)), (Fault::NameTwice, "flow".to_owned()));
}

#[test]
fn a_flow_name_is_a_kebab_word() {
    let bad = "[[flow]]\nname = \"New Contact\"\ndescription = \"flows/a.toml\"\n";
    assert_eq!(fault(&with(bad)).0, Fault::NameInvalid);
}

#[test]
fn a_description_is_a_relative_path_without_parent_parts() {
    for path in [
        "../flows/a.toml",
        "/flows/a.toml",
        "flows/../a.toml",
        "flows\\\\a.toml",
    ] {
        let text = with(&format!(
            "[[flow]]\nname = \"a\"\ndescription = \"{path}\"\n"
        ));
        assert_eq!(fault(&text).0, Fault::PathInvalid, "{path}");
    }
}

#[test]
fn a_description_outside_flows_is_refused() {
    for path in ["forms/a.toml", "a.toml", "flows/", "flowsx/a.toml"] {
        let text = with(&format!(
            "[[flow]]\nname = \"a\"\ndescription = \"{path}\"\n"
        ));
        assert_eq!(
            fault(&text),
            (Fault::FlowPathOutside, "flow[0].description".to_owned()),
            "{path}"
        );
    }
}

#[test]
fn a_flow_needs_both_keys_and_allows_no_other() {
    assert_eq!(
        fault(&with("[[flow]]\nname = \"a\"\n")).0,
        Fault::KeyMissing
    );
    assert_eq!(
        fault(&with("[[flow]]\ndescription = \"flows/a.toml\"\n")).0,
        Fault::KeyMissing
    );
    let extra = "[[flow]]\nname = \"a\"\ndescription = \"flows/a.toml\"\nstart = true\n";
    assert_eq!(fault(&with(extra)).0, Fault::KeyUnknown);
}

#[test]
fn the_installer_check_names_the_first_missing_file() {
    let file = parse(&with(TWO)).expect("reads");
    assert!(file.check_flow_files(|_| true).is_ok());
    let error = file
        .check_flow_files(|path| path == "flows/new-contact.toml")
        .expect_err("second is missing");
    assert_eq!(
        (error.fault(), error.place().to_owned()),
        (Fault::FlowMissing, "flow[1].description".to_owned())
    );
}
