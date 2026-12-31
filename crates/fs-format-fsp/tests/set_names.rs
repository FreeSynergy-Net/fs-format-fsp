//! The generic word sets a sheet may offer are a closed list of the host; every other name is refused by the reader (the host only gets the enum).

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::Fault;

fn with_sets(sets: &str) -> String {
    sheet("", &format!("sets = [{sets}]"), &[], "")
}

#[test]
fn the_short_name_read_is_no_set_with_or_without_a_version() {
    for set in [
        "{ set = \"read\" }",
        "{ set = \"read\", version = 1 }",
        "{ set = \"trash\", version = 1 }",
        "{ set = \"versions\", version = 1 }",
        "{ set = \"Records\", version = 1 }",
    ] {
        assert_eq!(
            refused(&with_sets(set)),
            at(Fault::SetUnknown, "kinds[0].sets[0].set"),
            "{set}"
        );
    }
}

#[test]
fn the_four_host_names_are_read() {
    for set in [
        "records",
        "records.trash",
        "records.versions",
        "records.read",
    ] {
        let sets = with_sets(&format!("{{ set = \"{set}\", version = 1 }}"));
        assert!(fs_format_fsp::parse_module(&sets).is_ok(), "{set}");
    }
}
