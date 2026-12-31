//! `Sees::Via`: one membership hop, checked in the format. The three kinds below copy the conversations, memberships and
//! messages kinds of the message sheet (tests/sheets/message-e4a4df1.toml, labels left out); every one of the seven
//! fields of the messages rule is refused when missing, naming no field, or of the wrong type; two hops and a writable
//! `unless` flag are refused.

mod common;

use common::{ROOT, at, refused};
use fs_format_fsp::{Fault, Sees, parse_module};

/// The messages rule of the message sheet.
const RULE: &str = "by = \"memberships\", of = \"conversation\", who = \"person\", on = \"context\", at = \"sent\", from = \"joinedAt\", until = \"leftAt\", unless = \"sharedHistory\"";

/// The fields of the memberships kind, as in the message sheet.
const STAY: &str = "\
  { name = \"conversation\", basic = \"reference\", target = \"Conversation\", required = true, read_only = true },
  { name = \"person\", basic = \"reference\", target = \"Person\", required = true, read_only = true },
  { name = \"joinedAt\", basic = \"dateTime\", read_only = true },
  { name = \"leftAt\", basic = \"dateTime\", read_only = true },
  { name = \"sharedHistory\", basic = \"flag\", read_only = true },";

fn sheet(rule: &str, stay: &str, tail: &str) -> String {
    format!(
        "{ROOT}
[[kinds]]
kind = \"conversations\"
object = \"Conversation\"
names = \"title\"
sees = [{{ by = \"memberships\", of = \"conversation\", who = \"person\" }}]
field = [{{ name = \"title\", basic = \"text\" }}]

[[kinds]]
kind = \"memberships\"
object = \"Membership\"
names = \"person\"
sees = [{{ by = \"memberships\", of = \"conversation\", who = \"person\", on = \"conversation\" }}]
field = [
{stay}
]

[[kinds]]
kind = \"messages\"
object = \"Message\"
names = \"body\"
sees = [{{ {rule} }}]
field = [
  {{ name = \"context\", basic = \"reference\", target = \"Conversation\", required = true, read_only = true }},
  {{ name = \"body\", basic = \"multilineText\", required = true }},
  {{ name = \"sent\", basic = \"dateTime\", read_only = true }},
]
{tail}"
    )
}

fn with_rule(rule: &str) -> String {
    sheet(rule, STAY, "")
}

/// The rule without `key`.
fn without(key: &str) -> String {
    let kept: Vec<&str> = RULE
        .split(", ")
        .filter(|pair| !pair.starts_with(&format!("{key} =")))
        .collect();
    kept.join(", ")
}

fn replaced(key: &str, value: &str) -> String {
    let pair = RULE
        .split(", ")
        .find(|pair| pair.starts_with(&format!("{key} =")))
        .expect(key);
    RULE.replace(pair, &format!("{key} = \"{value}\""))
}

fn place(key: &str) -> String {
    if key.is_empty() {
        "kinds[2].sees[0]".to_owned()
    } else {
        format!("kinds[2].sees[0].{key}")
    }
}

#[test]
fn the_message_rule_parses_into_one_closed_via() {
    let parsed = parse_module(&with_rule(RULE)).expect("via sheet");
    let wanted = Sees::Via {
        module: None,
        membership: "Membership".to_owned(),
        link: "conversation".to_owned(),
        who: "person".to_owned(),
        on: Some("context".to_owned()),
        at: Some("sent".to_owned()),
        from: Some("joined-at".to_owned()),
        until: Some("left-at".to_owned()),
        unless: Some("shared-history".to_owned()),
        holder: None,
    };
    assert_eq!(parsed.kinds[2].sees, [wanted]);
    let Sees::Via { on, at: time, .. } = &parsed.kinds[0].sees[0] else {
        panic!("the container's rule is a via")
    };
    assert_eq!((on, time), (&None, &None));
}

#[test]
fn each_missing_field_is_refused() {
    assert_eq!(
        refused(&with_rule(&without("by"))),
        at(Fault::SeesUnknown, &place(""))
    );
    for key in ["of", "who", "from", "until"] {
        assert_eq!(
            refused(&with_rule(&without(key))),
            at(Fault::KeyMissing, &place(key)),
            "{key}"
        );
    }
    // Without `at` the stay must be in force NOW (the host's clock): the rule stands.
    let now = parse_module(&with_rule(&without("at"))).expect("in force now");
    assert!(matches!(
        &now.kinds[2].sees[0],
        Sees::Via {
            at: None,
            from: Some(_),
            until: Some(_),
            ..
        }
    ));
    // Without `on` the record itself is the container, and a message is no conversation.
    assert_eq!(
        refused(&with_rule(&without("on"))),
        at(Fault::SeesContainerMismatch, &place("of"))
    );
    // `unless` alone, without the window it lifts, is refused; without `unless` the rule stands.
    let alone = "by = \"memberships\", of = \"conversation\", who = \"person\", on = \"context\", unless = \"sharedHistory\"";
    assert_eq!(
        refused(&with_rule(alone)),
        at(Fault::KeyMissing, &place("from"))
    );
    assert!(parse_module(&with_rule(&without("unless"))).is_ok());
}

#[test]
fn each_field_naming_no_field_is_refused() {
    let rows = [
        ("by", "stays"),
        ("of", "room"),
        ("who", "member"),
        ("on", "thread"),
        ("at", "posted"),
        ("from", "since"),
        ("until", "till"),
        ("unless", "history"),
    ];
    for (key, value) in rows {
        assert_eq!(
            refused(&with_rule(&replaced(key, value))),
            at(Fault::SheetEntryUnknown, &place(key)),
            "{key}"
        );
    }
}

#[test]
fn each_field_of_the_wrong_type_is_refused() {
    let rows = [
        ("of", "joinedAt"),
        ("who", "leftAt"),
        ("on", "body"),
        ("at", "body"),
        ("from", "sharedHistory"),
        ("until", "person"),
        ("unless", "joinedAt"),
    ];
    for (key, value) in rows {
        assert_eq!(
            refused(&with_rule(&replaced(key, value))),
            at(Fault::SeesFieldTypeWrong, &place(key)),
            "{key}"
        );
    }
    // A membership kind that is itself seen through the memberships is a second hop, refused before its fields.
    assert_eq!(
        refused(&with_rule(&replaced("by", "conversations"))),
        at(Fault::SeesTwoHops, &place("by"))
    );
}

#[test]
fn an_unknown_key_of_a_rule_is_refused() {
    let rule = format!("{RULE}, over = \"x\"");
    assert_eq!(
        refused(&with_rule(&rule)),
        at(Fault::KeyUnknown, &place("over"))
    );
}

#[test]
fn a_membership_seen_through_another_membership_is_two_hops_and_refused() {
    let stay = sheet(RULE, STAY, "
[[kinds]]
kind = \"seats\"
object = \"Seat\"
names = \"person\"
field = [
  { name = \"membership\", basic = \"reference\", target = \"Membership\" },
  { name = \"person\", basic = \"reference\", target = \"Person\" },
]
")
    .replace(
        "sees = [{ by = \"memberships\", of = \"conversation\", who = \"person\", on = \"conversation\" }]",
        "sees = [{ by = \"seats\", of = \"membership\", who = \"person\" }]",
    );
    // The first kind seen through the memberships (the conversations) is refused first.
    assert_eq!(
        refused(&stay),
        at(Fault::SeesTwoHops, "kinds[0].sees[0].by")
    );
}

#[test]
fn the_unless_flag_must_be_read_only_in_the_membership_kind() {
    let writable = STAY.replace("basic = \"flag\", read_only = true", "basic = \"flag\"");
    assert_ne!(writable, STAY);
    assert_eq!(
        refused(&sheet(RULE, &writable, "")),
        at(Fault::SeesUnlessWritable, &place("unless"))
    );
    assert!(parse_module(&sheet(RULE, STAY, "")).is_ok());
}
