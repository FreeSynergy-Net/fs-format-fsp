//! The root, the bounds, the commands and the display of a refusal: every refusal one row, every bound one row.

mod common;

use common::{at, command, refused, sheet, with_kind};
use fs_format_fsp::{
    Fault, MAX_COMMANDS, MAX_ENTRIES, MAX_FIELDS, MAX_KINDS, MAX_PARAMS, MAX_TEXT, parse_module,
};

#[test]
fn the_minimal_sheet_parses() {
    let parsed = parse_module(&sheet("", "", &[], "")).expect("minimal sheet");
    assert_eq!(parsed.kinds.len(), 1);
}

#[test]
fn a_hostile_one_mebibyte_text_is_refused_before_it_is_parsed() {
    let text = format!("module = \"{}\"\n", "x".repeat(1024 * 1024));
    assert_eq!(refused(&text), at(Fault::TooLong, ""));
}

#[test]
fn the_text_bound_is_exact() {
    let base = sheet("", "", &[], "");
    let padded = format!("{base}#{}\n", "x".repeat(MAX_TEXT - base.len() - 2));
    assert_eq!(padded.len(), MAX_TEXT);
    assert!(parse_module(&padded).is_ok());
    assert_eq!(refused(&format!("{padded} ")), at(Fault::TooLong, ""));
}

#[test]
fn a_text_that_is_not_toml_is_refused() {
    assert_eq!(refused("module = "), at(Fault::NotToml, ""));
}

#[test]
fn unknown_keys_are_refused_everywhere() {
    let rows = [
        (sheet("parents = []", "", &[], ""), "parents"),
        (with_kind("standard = true"), "kinds[0].standard"),
        (
            sheet("", "", &["{ name = \"a\", basic = \"text\", min = 1 }"], ""),
            "kinds[0].field[1].min",
        ),
        (
            sheet("", "", &[], &command("grants = []")),
            "commands[0].grants",
        ),
        (
            sheet(
                "",
                "",
                &[],
                &command("[[commands.params]]\npath = \"a\"\ntype = \"text\"\nrepeats = true"),
            ),
            "commands[0].params[0].repeats",
        ),
        (
            sheet(
                "requires = [{ module = \"person\", at_least = \"0.1.0\", pin = 1 }]",
                "",
                &[],
                "",
            ),
            "requires[0].pin",
        ),
        (
            with_kind("sees = [{ by = \"self\", who = \"title\", over = \"x\" }]"),
            "kinds[0].sees[0].over",
        ),
        (
            with_kind("sets = [{ set = \"records\", version = 1, extra = 1 }]"),
            "kinds[0].sets[0].extra",
        ),
    ];
    for (text, place) in rows {
        assert_eq!(refused(&text), at(Fault::KeyUnknown, place), "{text}");
    }
}

#[test]
fn missing_root_keys_are_refused() {
    for key in [
        "module",
        "contract",
        "contract_version",
        "scope",
        "form_source_level",
    ] {
        let mut text = String::new();
        for line in sheet("", "", &[], "").lines() {
            if !line.starts_with(&format!("{key} =")) {
                text.push_str(line);
                text.push('\n');
            }
        }
        assert_eq!(refused(&text), at(Fault::KeyMissing, key));
    }
}

#[test]
fn wrong_types_long_values_bad_names_and_versions_are_refused() {
    let root = |old: &str, new: &str| sheet("", "", &[], "").replacen(old, new, 1);
    assert_eq!(
        refused(&root("module = \"probe\"", "module = 1")),
        at(Fault::TypeWrong, "module")
    );
    let long = format!("module = \"{}\"", "a".repeat(300));
    assert_eq!(
        refused(&root("module = \"probe\"", &long)),
        at(Fault::ValueTooLong, "module")
    );
    assert_eq!(
        refused(&root("module = \"probe\"", "module = \"Probe\"")),
        at(Fault::NameInvalid, "module")
    );
    let version = root("contract_version = \"0.1.0\"", "contract_version = \"one\"");
    assert_eq!(
        refused(&version),
        at(Fault::VersionInvalid, "contract_version")
    );
    let host = sheet("host = \"newest\"", "", &[], "");
    assert_eq!(refused(&host), at(Fault::VersionInvalid, "host"));
    let level = root("form_source_level = 2", "form_source_level = 99");
    assert_eq!(
        refused(&level),
        at(Fault::NumberOutOfRange, "form_source_level")
    );
}

#[test]
fn words_of_no_closed_set_are_refused() {
    let scope = sheet("", "", &[], "").replace("own-contract", "shared");
    assert_eq!(refused(&scope), at(Fault::WordUnknown, "scope"));
    assert_eq!(
        refused(&sheet("rights = \"everyone\"", "", &[], "")),
        at(Fault::WordUnknown, "rights")
    );
    assert_eq!(
        refused(&with_kind("ai_access = \"all\"")),
        at(Fault::WordUnknown, "kinds[0].ai_access")
    );
    let access = sheet("", "", &[], &command("")).replace("\"write\"", "\"own\"");
    assert_eq!(
        refused(&access),
        at(Fault::WordUnknown, "commands[0].access")
    );
    let expect = sheet("", "", &[], &command("expect = \"maybe\""));
    assert_eq!(
        refused(&expect),
        at(Fault::WordUnknown, "commands[0].expect")
    );
}

#[test]
fn twice_named_modules_kinds_and_commands_are_refused() {
    let need = "{ module = \"person\", at_least = \"0.1.0\" }";
    let modules = sheet(&format!("requires = [{need}, {need}]"), "", &[], "");
    assert_eq!(
        refused(&modules),
        at(Fault::ModuleTwice, "requires[1].module")
    );
    let base = sheet("", "", &[], "");
    let kinds = format!("{base}{}", &base[base.find("[[kinds]]").expect("kinds")..]);
    assert_eq!(refused(&kinds), at(Fault::KindTwice, "kinds[1]"));
    let commands = sheet("", "", &[], &(command("") + &command("")));
    assert_eq!(
        refused(&commands),
        at(Fault::CommandTwice, "commands[1].capability")
    );
}

#[test]
fn the_list_bounds_are_held() {
    let base = sheet("", "", &[], "");
    let one_kind = &base[base.find("[[kinds]]").expect("kinds")..];
    let kinds: String = (0..=MAX_KINDS)
        .map(|n| {
            one_kind
                .replace("\"notes\"", &format!("\"notes{n}\""))
                .replace("\"Note\"", &format!("\"Note{n}\""))
        })
        .collect();
    assert_eq!(
        refused(&format!("{}{kinds}", common::ROOT)),
        at(Fault::TooMany, "kinds")
    );
    let fields: Vec<String> = (0..MAX_FIELDS)
        .map(|n| format!("{{ name = \"f{n}\", basic = \"text\" }}"))
        .collect();
    let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
    assert_eq!(
        refused(&sheet("", "", &fields, "")),
        at(Fault::TooMany, "kinds[0].field")
    );
    let commands: String = (0..=MAX_COMMANDS)
        .map(|n| command("").replace("note.create", &format!("note.c{n}")))
        .collect();
    assert_eq!(
        refused(&sheet("", "", &[], &commands)),
        at(Fault::TooMany, "commands")
    );
    let params = "[[commands.params]]\npath = \"a\"\ntype = \"text\"\n".repeat(MAX_PARAMS + 1);
    assert_eq!(
        refused(&sheet("", "", &[], &command(&params))),
        at(Fault::TooMany, "commands[0].params")
    );
    let words: Vec<String> = (0..=MAX_ENTRIES).map(|n| format!("\"w{n}\"")).collect();
    let choice = format!(
        "{{ name = \"c\", basic = \"choice\", choices = [{}] }}",
        words.join(", ")
    );
    assert_eq!(
        refused(&sheet("", "", &[&choice], "")),
        at(Fault::TooMany, "kinds[0].field[1].choices")
    );
}

#[test]
fn a_full_command_is_carried() {
    let tail = command(
        "call = \"FormSource.invoke\"\nhuman_only = true\nexpect = \"required\"\nhelp = { topic = \"note-create\", text = \"note.help\" }\n[[commands.params]]\npath = \"inReplyTo\"\ntype = \"reference\"\nfield = \"repliesTo\"\nmin = 1\norder = 2\nsource = { form = \"choices@1.0.0\", scope = \"role\" }",
    );
    let parsed = parse_module(&sheet("", "", &[], &tail)).expect("command");
    let command = &parsed.commands[0];
    assert!(command.human_only && command.expect_revision);
    assert_eq!(command.help.as_ref().expect("help").topic, "note-create");
    assert_eq!(command.params[0].path, "inReplyTo");
    assert_eq!(command.params[0].field.as_deref(), Some("replies-to"));
    assert_eq!(
        command.params[0].source.as_ref().expect("source").form,
        "choices@1.0.0"
    );
}

#[test]
fn a_refusal_is_shown_escaped_and_never_raw() {
    // The TOML escapes give a key with a bidirectional override and a line feed in it.
    let text = sheet("\"a\\u202Eb\\n\" = 1", "", &[], "");
    let error = parse_module(&text).expect_err("unknown key");
    assert_eq!(error.fault(), Fault::KeyUnknown);
    let shown = error.to_string();
    assert!(shown.starts_with("key-unknown: unknown key ("), "{shown}");
    assert!(
        shown.contains("\\u{202E}") && shown.contains("\\n"),
        "{shown}"
    );
    assert!(
        !shown.contains('\u{202E}') && !shown.contains('\n'),
        "{shown}"
    );
}
