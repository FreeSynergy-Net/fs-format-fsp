//! The two roles of an fsp file: the role is named and checked, a section of the other role is refused, and the
//! components of a frontend are ids with version floors.

use std::fmt::Write as _;

use fs_format_fsp::{Fault, Fsp, parse, parse_module, parse_program};

mod common;

const PROGRAM: &str = "format = \"fsp/1\"\nrole = \"program\"\n[program]\nname = \"tasks\"\nversion = \"0.0.24\"\ntitle = \"t\"\nicon = \"i\"\n[[frontend]]\nname = \"board\"\ndescription = \"forms/board.toml\"\nstart = true\n";

fn program_fault(text: &str) -> (Fault, String) {
    let error = parse_program(text).expect_err(text);
    (error.fault(), error.place().to_owned())
}

fn place(fault: Fault, place: &str) -> (Fault, String) {
    (fault, place.to_owned())
}

#[test]
fn the_role_asked_for_is_the_role_of_the_file() {
    let module = common::sheet("", "", &[], "");
    assert!(parse_module(&module).is_ok());
    assert!(parse_program(PROGRAM).is_ok());
    assert_eq!(parse_module(PROGRAM).unwrap_err().fault(), Fault::RoleWrong);
    assert_eq!(
        parse_program(&module).unwrap_err().fault(),
        Fault::RoleWrong
    );
    assert_eq!(parse_module(PROGRAM).unwrap_err().place(), "role");
}

#[test]
fn the_open_entry_point_gives_the_role_the_file_names() {
    assert!(matches!(parse(PROGRAM), Ok(Fsp::Program(_))));
    let module = common::sheet("", "", &[], "");
    assert!(matches!(parse(&module), Ok(Fsp::Module(_))));
}

#[test]
fn a_program_file_refuses_every_section_of_the_module_role() {
    for key in [
        "contract",
        "contract_version",
        "scope",
        "form_source_level",
        "provides",
        "host",
        "rights",
        "requires",
        "commands",
        "kinds",
        "projections",
        "natives",
        "sees",
        "vault",
    ] {
        let text = PROGRAM.replacen("[program]", &format!("{key} = 1\n[program]"), 1);
        assert_eq!(
            program_fault(&text),
            place(Fault::SectionNotForRole, key),
            "{key}"
        );
        let table = format!("{PROGRAM}[[{key}]]\nx = 1\n");
        assert_eq!(
            program_fault(&table),
            place(Fault::SectionNotForRole, key),
            "{key}"
        );
    }
}

#[test]
fn a_module_file_refuses_every_section_of_the_program_role() {
    for key in ["program", "frontend", "components"] {
        let text = common::sheet(&format!("[[{key}]]\nx = 1\n"), "", &[], "");
        let error = parse_module(&text).unwrap_err();
        assert_eq!(error.fault(), Fault::SectionNotForRole, "{key}");
        assert_eq!(error.place(), key, "{key}");
    }
}

#[test]
fn the_program_file_with_a_hostile_rights_section_gets_no_rights() {
    let text = format!("{PROGRAM}[rights]\nowner = \"everyone\"\n");
    assert_eq!(
        program_fault(&text),
        place(Fault::SectionNotForRole, "rights")
    );
}

fn with_components(rows: &str) -> String {
    format!("{PROGRAM}{rows}")
}

#[test]
fn components_are_ids_with_a_version_floor() {
    let text = with_components(
        "[[components]]\nid = \"list-view\"\nmin_version = \"0.3.0\"\n[[components]]\nid = \"text-input\"\nmin_version = \"1.0.0\"\n",
    );
    let file = parse_program(&text).unwrap();
    let rows: Vec<_> = file
        .components()
        .iter()
        .map(|c| (c.id.as_str().to_owned(), c.min_version.to_string()))
        .collect();
    assert_eq!(
        rows,
        [
            ("list-view".to_owned(), "0.3.0".to_owned()),
            ("text-input".to_owned(), "1.0.0".to_owned())
        ]
    );
    assert_eq!(parse_program(PROGRAM).unwrap().components().len(), 0);
}

#[test]
fn a_component_row_is_checked_key_by_key() {
    let row = |id: &str, version: &str| {
        with_components(&format!(
            "[[components]]\nid = \"{id}\"\nmin_version = \"{version}\"\n"
        ))
    };
    assert_eq!(
        program_fault(&row("List View", "1.0.0")),
        place(Fault::NameInvalid, "components[0].id")
    );
    assert_eq!(
        program_fault(&row("list-view", ">=1.0.0")),
        place(Fault::VersionInvalid, "components[0].min_version")
    );
    assert_eq!(
        program_fault(&row("list-view", "1.0")),
        place(Fault::VersionInvalid, "components[0].min_version")
    );
    assert_eq!(
        program_fault(&with_components("[[components]]\nid = \"a\"\n")),
        place(Fault::KeyMissing, "components[0].min_version")
    );
    assert_eq!(
        program_fault(&with_components(
            "[[components]]\nid = \"a\"\nmin_version = \"1.0.0\"\ndigest = \"x\"\n"
        )),
        place(Fault::KeyUnknown, "components[0].digest")
    );
}

#[test]
fn a_component_is_named_once_and_there_are_at_most_sixteen() {
    let one = "[[components]]\nid = \"a\"\nmin_version = \"1.0.0\"\n";
    assert_eq!(
        program_fault(&with_components(&format!("{one}{one}"))),
        place(Fault::NameTwice, "components")
    );
    let many = |count: usize| {
        let mut text = String::new();
        for i in 0..count {
            let _ = writeln!(
                text,
                "[[components]]\nid = \"c{i:02}x\"\nmin_version = \"1.0.0\""
            );
        }
        text
    };
    assert!(parse_program(&with_components(&many(16))).is_ok());
    assert_eq!(
        program_fault(&with_components(&many(17))),
        place(Fault::TooMany, "components")
    );
}

#[test]
fn the_format_key_is_first_by_its_own_check_in_both_roles() {
    let swap = |text: &str, role: &str| {
        text.replacen(
            &format!("format = \"fsp/1\"\nrole = \"{role}\"\n"),
            &format!("role = \"{role}\"\nformat = \"fsp/1\"\n"),
            1,
        )
    };
    let module = swap(&common::sheet("", "", &[], ""), "module");
    assert_eq!(
        parse_module(&module).unwrap_err().fault(),
        Fault::FormatNotFirst
    );
    let program = swap(PROGRAM, "program");
    assert_eq!(program_fault(&program).0, Fault::FormatNotFirst);
}

#[test]
fn a_pre_release_floor_is_a_typed_floor() {
    let text = with_components("[[components]]\nid = \"a\"\nmin_version = \"1.0.0-rc.1\"\n");
    let file = parse_program(&text).unwrap();
    assert_eq!(file.components()[0].min_version.to_string(), "1.0.0-rc.1");
}
