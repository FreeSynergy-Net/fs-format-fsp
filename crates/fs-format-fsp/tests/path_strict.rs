//! A description path (frontend or flow) is a clean relative path: no empty, `.` or `..` part, no control character.

use fs_format_fsp::{DescriptionPath, Fault, parse_program as parse};

const HEAD: &str = "format = \"fsp/1\"\nrole = \"program\"\n[program]\nname = \"contacts\"\nversion = \"0.1.0\"\ntitle = \"t\"\nicon = \"i\"\n";

const BAD: [&str; 12] = [
    "", "/a", "a/", "a//b", "a/./b", "./a", "a/../b", "a\\b", "a:b", "a\nb", "a\tb", "a\u{7f}b",
];

#[test]
fn a_clean_relative_path_is_read_as_written() {
    for path in [
        "forms/list.toml",
        "flows/new-contact.toml",
        "a",
        "a/b/c.toml",
    ] {
        assert_eq!(DescriptionPath::parse(path).expect(path).as_str(), path);
    }
}

#[test]
fn every_unclean_path_is_refused() {
    for path in BAD {
        assert_eq!(
            DescriptionPath::parse(path),
            Err(Fault::PathInvalid),
            "{path:?}"
        );
    }
}

#[test]
fn a_frontend_and_a_flow_use_the_same_rule() {
    for path in [
        "forms//list.toml",
        "forms/./list.toml",
        "forms/li\\nst.toml",
    ] {
        let frontend = format!(
            "{HEAD}[[frontend]]\nname = \"list\"\ndescription = \"{path}\"\nstart = true\n"
        );
        let error = parse(&frontend).expect_err(path);
        assert_eq!(error.fault(), Fault::PathInvalid, "frontend {path}");
        let flow = format!(
            "{HEAD}[[frontend]]\nname = \"list\"\ndescription = \"forms/list.toml\"\nstart = true\n[[flow]]\nname = \"a\"\ndescription = \"{path}\"\n"
        );
        let error = parse(&flow).expect_err(path);
        assert_eq!(error.fault(), Fault::PathInvalid, "flow {path}");
    }
}
