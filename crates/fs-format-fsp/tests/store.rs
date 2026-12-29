//! `store`, `served_by` and `in_timeline`: where the records of a kind live and whether they show in a person's timeline.

mod common;

use common::{at, refused, with_kind};
use fs_format_fsp::{Fault, ServedBy, Store, parse_module};

#[test]
fn the_defaults_are_the_host_table_and_a_timeline_entry() {
    let kind = &parse_module(&with_kind("")).unwrap().kinds[0];
    assert_eq!(kind.store, Store::Host);
    assert!(kind.in_timeline);
    let explicit = parse_module(&with_kind("store = \"host\"")).unwrap();
    assert_eq!(explicit.kinds[0].store, Store::Host);
}

#[test]
fn a_kind_without_a_table_names_the_host_word_that_serves_it() {
    let text = with_kind("store = \"none\"\nserved_by = \"person_feed\"");
    let kind = &parse_module(&text).unwrap().kinds[0];
    assert_eq!(kind.store, Store::ServedBy(ServedBy::PersonFeed));
    assert_eq!(ServedBy::PersonFeed.word(), "person_feed");
}

#[test]
fn the_two_keys_come_together() {
    assert_eq!(
        refused(&with_kind("store = \"none\"")),
        at(Fault::StorePairBroken, "kinds[0].store")
    );
    assert_eq!(
        refused(&with_kind("served_by = \"person_feed\"")),
        at(Fault::StorePairBroken, "kinds[0].served_by")
    );
    assert_eq!(
        refused(&with_kind("store = \"host\"\nserved_by = \"person_feed\"")),
        at(Fault::StorePairBroken, "kinds[0].served_by")
    );
}

#[test]
fn an_unknown_word_is_refused() {
    assert_eq!(
        refused(&with_kind("store = \"none\"\nserved_by = \"person-feed\"")),
        at(Fault::WordUnknown, "kinds[0].served_by")
    );
    assert_eq!(
        refused(&with_kind("store = \"cloud\"")),
        at(Fault::WordUnknown, "kinds[0].store")
    );
}

#[test]
fn a_kind_can_say_it_never_shows_in_a_timeline() {
    let kind = &parse_module(&with_kind("in_timeline = false"))
        .unwrap()
        .kinds[0];
    assert!(!kind.in_timeline);
    assert!(
        parse_module(&with_kind("in_timeline = true"))
            .unwrap()
            .kinds[0]
            .in_timeline
    );
    assert_eq!(
        refused(&with_kind("in_timeline = \"no\"")),
        at(Fault::TypeWrong, "kinds[0].in_timeline")
    );
}
