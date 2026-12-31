//! A module's own command word may not be a catalog synonym of another word.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, parse_module};

/// A sheet with one command whose capability is `capability`.
fn with_capability(capability: &str) -> String {
    let command = format!(
        "\n[[commands]]\ncapability = \"{capability}\"\nobject = \"Note\"\nactivity = \"Create\"\naccess = \"write\"\n"
    );
    sheet("", "", &[], &command)
}

#[test]
fn a_synonym_of_the_catalog_is_refused() {
    for word in ["getobject", "createitem", "deleteobject", "getchildren"] {
        let text = with_capability(&format!("note.{word}"));
        assert_eq!(
            refused(&text),
            at(Fault::SheetWordIsSynonym, "commands[0].capability"),
            "{word}"
        );
    }
}

#[test]
fn a_canonical_word_and_an_own_word_are_accepted() {
    for word in ["update", "create", "get", "mine"] {
        assert!(
            parse_module(&with_capability(&format!("note.{word}"))).is_ok(),
            "{word}"
        );
    }
}

#[test]
fn only_the_word_part_counts() {
    assert!(parse_module(&with_capability("getobject.mine")).is_ok());
}
