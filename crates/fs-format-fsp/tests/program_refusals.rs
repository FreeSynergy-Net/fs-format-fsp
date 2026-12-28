//! The program file: every refusal and every bound, one row each.

use fs_format_fsp::{Fault, parse_program as parse};

const HEAD: &str = "format = \"fsp/1\"\nrole = \"program\"\n[program]\nname = \"tasks\"\nversion = \"0.0.24\"\ntitle = \"t\"\nicon = \"i\"\n";
const FRONTEND: &str =
    "[[frontend]]\nname = \"board\"\ndescription = \"forms/board.toml\"\nstart = true\n";

fn fault(text: &str) -> (Fault, String) {
    let error = parse(text).expect_err(text);
    (error.fault(), error.place().to_owned())
}

fn with(parts: &[&str]) -> String {
    parts.concat()
}

/// The head with `line` as a root key, between `format` and `[program]`.
fn top(line: &str) -> String {
    HEAD.replacen("\n[program]", &format!("\n{line}\n[program]"), 1) + FRONTEND
}

fn place(fault: Fault, place: &str) -> (Fault, String) {
    (fault, place.to_owned())
}

#[test]
fn missing_keys_are_refused() {
    for key in ["name", "version", "title", "icon"] {
        let head: Vec<_> = HEAD.lines().filter(|l| !l.starts_with(key)).collect();
        let text = with(&[&head.join("\n"), "\n", FRONTEND]);
        assert_eq!(
            fault(&text),
            (Fault::KeyMissing, format!("program.{key}")),
            "{key}"
        );
    }
    assert_eq!(
        fault("format = \"fsp/1\"\nrole = \"program\"\n").1,
        "program"
    );
    let module = with(&[HEAD, "[[module]]\nname = \"a\"\n", FRONTEND]);
    assert_eq!(
        fault(&module),
        place(Fault::KeyMissing, "module[0].requires")
    );
    let frontend = with(&[HEAD, "[[frontend]]\nname = \"b\"\nstart = true\n"]);
    assert_eq!(
        fault(&frontend),
        place(Fault::KeyMissing, "frontend[0].description")
    );
}

#[test]
fn wrong_types_are_refused() {
    let name = with(&[&HEAD.replace("\"tasks\"", "1"), FRONTEND]);
    assert_eq!(fault(&name), place(Fault::TypeWrong, "program.name"));
    assert_eq!(
        fault(&HEAD.replacen("\n[program]", "\nfrontend = 1\n[program]", 1)).0,
        Fault::TypeWrong
    );
    assert_eq!(fault(&top("module = [1]")).0, Fault::TypeWrong);
    let start = with(&[
        HEAD,
        "[[frontend]]\nname = \"b\"\ndescription = \"x\"\nstart = \"yes\"\n",
    ]);
    assert_eq!(fault(&start), place(Fault::TypeWrong, "frontend[0].start"));
}

#[test]
fn names_versions_and_requirements_are_checked() {
    let at = |from: &str, to: &str| fault(&with(&[&HEAD.replace(from, to), FRONTEND]));
    assert_eq!(
        at("\"tasks\"", "\"Tasks\""),
        place(Fault::NameInvalid, "program.name")
    );
    assert_eq!(
        at("\"tasks\"", "\"fs-tasks\""),
        place(Fault::NameInvalid, "program.name")
    );
    assert_eq!(
        at("0.0.24", "0.24"),
        place(Fault::VersionInvalid, "program.version")
    );
    assert_eq!(
        at("\"t\"", "\"Not Kebab\""),
        place(Fault::NameInvalid, "program.title")
    );
    assert_eq!(
        at("\"i\"", "\"/icons/a.svg\""),
        place(Fault::NameInvalid, "program.icon")
    );
    let module = |name: &str, requires: &str| {
        let entry = format!("[[module]]\nname = \"{name}\"\nrequires = \"{requires}\"\n");
        fault(&with(&[HEAD, &entry, FRONTEND]))
    };
    assert_eq!(
        module("Task", "1"),
        place(Fault::NameInvalid, "module[0].name")
    );
    assert_eq!(
        module("task", "bogus"),
        place(Fault::VersionInvalid, "module[0].requires")
    );
    let frontend = with(&[
        HEAD,
        "[[frontend]]\nname = \"B\"\ndescription = \"x\"\nstart = true\n",
    ]);
    assert_eq!(
        fault(&frontend),
        place(Fault::NameInvalid, "frontend[0].name")
    );
}

#[test]
fn a_description_path_is_relative_inside_the_package() {
    let text = |path: &str| {
        let entry = format!("[[frontend]]\nname = \"b\"\ndescription = \"{path}\"\nstart = true\n");
        with(&[HEAD, &entry])
    };
    for path in [
        "../x.toml",
        "a/../x.toml",
        "/x.toml",
        "a\\\\b.toml",
        "c:x.toml",
        "a:b",
        "",
    ] {
        assert_eq!(
            fault(&text(path)),
            place(Fault::PathInvalid, "frontend[0].description"),
            "{path}"
        );
    }
    for path in ["forms/board.toml", "board.toml", "a/..b/c", "a/b.c/d"] {
        assert!(parse(&text(path)).is_ok(), "{path}");
    }
}

#[test]
fn exactly_one_frontend_starts() {
    let second = |start: &str| {
        format!(
            "[[frontend]]\nname = \"list\"\ndescription = \"forms/list.toml\"\nstart = {start}\n"
        )
    };
    assert!(parse(&with(&[HEAD, FRONTEND, &second("false")])).is_ok());
    assert_eq!(
        fault(&with(&[HEAD, FRONTEND, &second("true")])).0,
        Fault::SeveralStartFrontends
    );
    assert_eq!(fault(HEAD).0, Fault::NoStartFrontend);
    assert_eq!(
        fault(&with(&[HEAD, &FRONTEND.replace("true", "false")])).0,
        Fault::NoStartFrontend
    );
}

#[test]
fn a_name_is_given_once() {
    let module = "[[module]]\nname = \"a\"\nrequires = \"1\"\n";
    assert_eq!(
        fault(&with(&[HEAD, module, module, FRONTEND])).0,
        Fault::NameTwice
    );
    let second = "[[frontend]]\nname = \"board\"\ndescription = \"x\"\n";
    assert_eq!(fault(&with(&[HEAD, FRONTEND, second])).0, Fault::NameTwice);
}

fn many(kind: &str, count: usize) -> String {
    (0..count)
        .map(|i| match kind {
            "module" => format!("[[module]]\nname = \"m{i:02}x\"\nrequires = \"1\"\n"),
            _ => format!(
                "[[frontend]]\nname = \"f{i:02}x\"\ndescription = \"x\"\nstart = {}\n",
                i == 0
            ),
        })
        .collect()
}

#[test]
fn sixteen_modules_and_frontends_pass_and_seventeen_are_refused() {
    assert!(parse(&with(&[HEAD, &many("module", 16), FRONTEND])).is_ok());
    assert_eq!(
        fault(&with(&[HEAD, &many("module", 17), FRONTEND])),
        place(Fault::TooMany, "module")
    );
    assert!(parse(&with(&[HEAD, &many("frontend", 16)])).is_ok());
    assert_eq!(
        fault(&with(&[HEAD, &many("frontend", 17)])),
        place(Fault::TooMany, "frontend")
    );
}

#[test]
fn the_text_of_64_kib_passes_and_one_more_byte_is_refused() {
    let padded = |len: usize| {
        let base = with(&[HEAD, FRONTEND, "# "]);
        format!("{base}{}", "a".repeat(len - base.len()))
    };
    assert!(parse(&padded(64 * 1024)).is_ok());
    assert_eq!(fault(&padded(64 * 1024 + 1)).0, Fault::TooLong);
}

#[test]
fn the_refusal_is_program_file_syntax_with_the_place() {
    let refusal = parse(&top("extra = 1")).unwrap_err().refusal();
    assert_eq!(refusal.code.as_text(), "fsp-syntax");
    assert_eq!(
        refusal.detail.as_deref(),
        Some("key-unknown: unknown key (extra)")
    );
}

#[test]
fn the_error_text_escapes_a_hostile_key_and_cuts_a_long_place() {
    let hostile = with(&[HEAD, FRONTEND, "\"a\\u001b[31m\\u202e\" = 1\n"]);
    let error = parse(&hostile).expect_err("an unknown key");
    assert_eq!(error.fault(), Fault::KeyUnknown);
    let text = error.to_string();
    assert!(text.contains("a\\u{1B}[31m\\u{202E}"), "{text}");
    assert!(
        !text.chars().any(|c| c.is_control() || c == '\u{202E}'),
        "{text}"
    );

    let long = with(&[HEAD, FRONTEND, &format!("\"{}\" = 1\n", "k".repeat(5000))]);
    let error = parse(&long).expect_err("an unknown key");
    assert!(error.place().len() <= 256, "{}", error.place().len());
    assert!(error.to_string().len() < 300);
}
