//! The rules of a kind: references outside the sheet, `sees` onto its closed shapes, `sets`, `ai_access` and word
//! policies; every refusal one row.

mod common;

use common::{at, refused, sheet, with_field, with_kind};
use fs_format_fsp::{AiAccess, Fault, Sees, WordSet, parse_module};

fn first_kind(text: &str) -> fs_format_fsp::KindSource {
    parse_module(text).expect(text).kinds.remove(0)
}

#[test]
fn a_reference_outside_the_sheet_is_left_to_the_host() {
    let kind = first_kind(&with_field(
        "{ name = \"author\", basic = \"reference\", target = \"Person\" }",
    ));
    assert_eq!(kind.refs, [("author".to_owned(), "Person".to_owned())]);
}

#[test]
fn sees_maps_onto_the_closed_shapes() {
    let flag = "{ name = \"published\", basic = \"flag\", read_only = true }";
    let author = "{ name = \"author\", basic = \"reference\", target = \"Person\" }";
    let reader = "{ name = \"reader\", basic = \"reference\", target = \"Person\" }";
    let rows = [
        ("", vec![]),
        ("sees = []", vec![]),
        (
            "sees = [{ published = true }]",
            vec![Sees::Flag("published".to_owned())],
        ),
        ("sees = [{ via = \"author\" }]", vec![Sees::Native]),
        (
            "sees = [{ by = \"self\", who = \"reader\" }]",
            vec![Sees::Native],
        ),
        (
            "sees = [{ published = true }, { via = \"author\" }]",
            vec![Sees::Flag("published".to_owned()), Sees::Native],
        ),
    ];
    for (lines, shape) in rows {
        assert_eq!(
            first_kind(&sheet("", lines, &[flag, author, reader], "")).sees,
            shape,
            "{lines}"
        );
    }
}

#[test]
fn sees_of_no_known_shape_is_refused() {
    let text = |lines: &str| {
        sheet(
            "",
            lines,
            &[
                "{ name = \"published\", basic = \"flag\" }",
                "{ name = \"state\", basic = \"text\" }",
            ],
            "",
        )
    };
    assert_eq!(
        refused(&text("sees = [{ state = true }]")),
        at(Fault::SeesFlagNotFlag, "kinds[0].sees[0].state")
    );
    assert_eq!(
        refused(&text("sees = [{ published = false }]")),
        at(Fault::SeesUnknown, "kinds[0].sees[0]")
    );
    assert_eq!(
        refused(&text("sees = [{ published = true, state = true }]")),
        at(Fault::SeesUnknown, "kinds[0].sees[0]")
    );
    assert_eq!(
        refused(&text("sees = [\"owner\"]")),
        at(Fault::TypeWrong, "kinds[0].sees")
    );
    // `by = "self"` names a field of the kind: a `who` that is not one is refused, not accepted as a name.
    assert_eq!(
        refused(&text("sees = [{ by = \"self\", who = \"nobody\" }]")),
        at(Fault::SheetEntryUnknown, "kinds[0].sees[0].who")
    );
}

#[test]
fn sets_are_the_closed_word_sets_of_version_one() {
    let all = "sets = [{ set = \"records\", version = 1 }, { set = \"records.trash\", version = 1 }, { set = \"records.versions\", version = 1 }, { set = \"records.read\", version = 1 }]";
    assert_eq!(
        first_kind(&with_kind(all)).sets,
        [
            WordSet::Records,
            WordSet::Trash,
            WordSet::Versions,
            WordSet::Read
        ]
    );
    let unknown = with_kind("sets = [{ set = \"items\", version = 1 }]");
    assert_eq!(
        refused(&unknown),
        at(Fault::SetUnknown, "kinds[0].sets[0].set")
    );
    let version = with_kind("sets = [{ set = \"records\", version = 2 }]");
    assert_eq!(
        refused(&version),
        at(Fault::SetVersionUnknown, "kinds[0].sets[0].version")
    );
    let twice = with_kind(
        "sets = [{ set = \"records\", version = 1 }, { set = \"records\", version = 1 }]",
    );
    assert_eq!(refused(&twice), at(Fault::SetTwice, "kinds[0].sets[1].set"));
}

#[test]
fn ai_access_is_carried_and_no_word_means_no() {
    assert_eq!(first_kind(&with_kind("")).ai_access, AiAccess::No);
    assert_eq!(
        first_kind(&with_kind("ai_access = \"read\"")).ai_access,
        AiAccess::Read
    );
    assert_eq!(
        first_kind(&with_kind("ai_access = \"write\"")).ai_access,
        AiAccess::Write
    );
}

#[test]
fn a_word_with_two_policies_is_refused() {
    let words =
        with_kind("words = [{ word = \"delete\" }, { word = \"delete\", human_only = true }]");
    assert_eq!(
        refused(&words),
        at(Fault::WordTwice, "kinds[0].words[1].word")
    );
    let absent = with_kind(
        "words = [{ word = \"delete\" }]\nabsent = [{ function = \"delete\", reason = \"note.why\" }]",
    );
    assert_eq!(
        refused(&absent),
        at(Fault::WordTwice, "kinds[0].absent[0].function")
    );
}
