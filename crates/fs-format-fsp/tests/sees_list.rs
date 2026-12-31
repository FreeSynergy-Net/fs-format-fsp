//! `sees` as a bounded list read as OR, and a membership kind of another sheet: every rule one row.

mod common;

use common::{at, refused, sheet};
use fs_format_fsp::{Fault, Holder, SEES_MOST, Sees, parse_module};

const FLAG: &str = "{ name = \"published\", basic = \"flag\", read_only = true }";
const OTHER: &str = "{ name = \"shared\", basic = \"flag\", read_only = true }";
const AUTHOR: &str = "{ name = \"author\", basic = \"reference\", target = \"Person\" }";
const GROUP: &str = "{ name = \"group\", basic = \"reference\", target = \"Group\" }";
const WHO: &str = "{ name = \"person\", basic = \"reference\", target = \"Person\" }";
const NAMES: &str = "[projections.names]\nwords = [\"notes.names.get\"]\nkinds = [{ kind = \"notes\", fields = [\"published\"] }]\n";

fn sees_of(lines: &str, tail: &str) -> Vec<Sees> {
    let text = sheet("", lines, &[FLAG, OTHER, AUTHOR, GROUP, WHO], tail);
    parse_module(&text).expect(lines).kinds.remove(0).sees
}

fn refusal(lines: &str, tail: &str) -> (Fault, String) {
    refused(&sheet("", lines, &[FLAG, OTHER, AUTHOR, GROUP, WHO], tail))
}

#[test]
fn several_entries_are_kept_in_order_each_in_its_own_shape() {
    let sees = sees_of(
        "sees = [{ published = true }, { shared = true }, { via = \"author\" }]",
        "",
    );
    assert_eq!(
        sees,
        [
            Sees::Flag("published".to_owned()),
            Sees::Flag("shared".to_owned()),
            Sees::Native
        ]
    );
}

#[test]
fn the_list_holds_at_most_four_entries() {
    assert_eq!(SEES_MOST, 4);
    let four = "sees = [{ published = true }, { shared = true }, { via = \"author\" }, { by = \"self\", who = \"author\" }]";
    assert_eq!(sees_of(four, "").len(), 4);
    let five = "sees = [{ published = true }, { shared = true }, { via = \"author\" }, { by = \"self\", who = \"author\" }, { via = \"group\" }]";
    assert_eq!(refusal(five, ""), at(Fault::SeesTooMany, "kinds[0].sees"));
}

#[test]
fn an_entry_of_a_closed_shape_does_not_stand_twice_but_native_rules_may() {
    assert_eq!(
        refusal("sees = [{ published = true }, { published = true }]", ""),
        at(Fault::SeesEntryTwice, "kinds[0].sees[1]")
    );
    let two_native = sees_of("sees = [{ via = \"author\" }, { via = \"group\" }]", "");
    assert_eq!(two_native, [Sees::Native, Sees::Native]);
}

#[test]
fn one_flag_is_not_both_whole_and_through_a_projection() {
    let through = "{ published = true, only_through = \"names\" }";
    assert_eq!(
        refusal(
            &format!("sees = [{{ published = true }}, {through}]"),
            NAMES
        ),
        at(Fault::SeesFlagBoth, "kinds[0].sees[1]")
    );
    assert_eq!(
        refusal(
            &format!("sees = [{through}, {{ published = true }}]"),
            NAMES
        ),
        at(Fault::SeesFlagBoth, "kinds[0].sees[1]")
    );
    // two different flags, one whole and one through a projection, are fine
    let mixed = sees_of(&format!("sees = [{{ shared = true }}, {through}]"), NAMES);
    assert_eq!(mixed.len(), 2);
}

#[test]
fn the_projection_check_names_the_entry() {
    let through = "sees = [{ shared = true }, { published = true, only_through = \"names\" }]";
    assert_eq!(
        refusal(through, ""),
        at(Fault::FlagThroughProjection, "kinds[0].sees[1]")
    );
}

#[test]
fn a_membership_kind_of_another_sheet_is_named_by_module_and_kind() {
    let sees = sees_of(
        "sees = [{ by = \"groups.EffectiveMembership\", of = \"group\", who = \"person\" }]",
        "",
    );
    let [
        Sees::Via {
            module,
            membership,
            link,
            who,
            ..
        },
    ] = sees.as_slice()
    else {
        panic!("one via");
    };
    assert_eq!(module.as_deref(), Some("groups"));
    assert_eq!(membership, "EffectiveMembership");
    assert_eq!((link.as_str(), who.as_str()), ("group", "person"));
}

#[test]
fn another_sheet_via_is_read_beside_a_flag_entry_and_checks_the_records_own_fields() {
    let both = sees_of(
        "sees = [{ published = true }, { by = \"groups.EffectiveMembership\", of = \"group\", who = \"person\", on = \"group\" }]",
        "",
    );
    assert_eq!(both.len(), 2);
    assert_eq!(
        refusal(
            "sees = [{ by = \"groups.EffectiveMembership\", of = \"group\", who = \"person\", on = \"missing\" }]",
            ""
        ),
        at(Fault::SheetEntryUnknown, "kinds[0].sees[0].on")
    );
}

#[test]
fn a_badly_spelt_qualified_name_is_refused_at_by() {
    for bad in [
        "Groups.EffectiveMembership",
        "groups.effective",
        "groups.",
        ".Kind",
    ] {
        let line = format!("sees = [{{ by = \"{bad}\", of = \"group\", who = \"person\" }}]");
        assert_eq!(
            refusal(&line, ""),
            at(Fault::NameInvalid, "kinds[0].sees[0].by"),
            "{bad}"
        );
    }
}

#[test]
fn a_via_may_ask_for_a_human_holder_and_an_in_force_stay() {
    let line = "sees = [{ by = \"groups.EffectiveMembership\", of = \"group\", who = \"person\", from = \"since\", until = \"left\", holder = \"human\" }]";
    let fields = [FLAG, OTHER, AUTHOR, GROUP, WHO];
    let text = sheet("", line, &fields, "");
    let sees = parse_module(&text).expect("via").kinds.remove(0).sees;
    let [
        Sees::Via {
            holder,
            at: time,
            from,
            until,
            ..
        },
    ] = sees.as_slice()
    else {
        panic!("one via");
    };
    assert_eq!(*holder, Some(Holder::Human));
    assert_eq!(
        (time.as_deref(), from.as_deref(), until.as_deref()),
        (None, Some("since"), Some("left"))
    );
    let bad = line.replace("human", "robot");
    assert_eq!(
        refused(&sheet("", &bad, &fields, "")),
        at(Fault::SeesUnknown, "kinds[0].sees[0].holder")
    );
    let half = "sees = [{ by = \"groups.EffectiveMembership\", of = \"group\", who = \"person\", from = \"since\" }]";
    assert_eq!(
        refused(&sheet("", half, &fields, "")),
        at(Fault::KeyMissing, "kinds[0].sees[0].until")
    );
}
