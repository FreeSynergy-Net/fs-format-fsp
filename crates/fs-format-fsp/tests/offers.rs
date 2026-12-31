//! The offers of a kind derived from its sheet: the words of its sets and parts, the readable fields with their value kind,
//! the parts, and the rule that nothing is typed twice.

mod common;
mod offers_common;

use std::collections::BTreeSet;

use common::{sheet, with_kind};
use fs_format_fsp::{FieldType, ObjectKind, VALUE_KINDS, offers_of, value_kind};
use offers_common::{MESSAGE, document_fixed, first, item_words, kind_named, part, words};

#[test]
fn a_real_sheet_gives_its_words_fields_and_parts() {
    let writing = offers_of(&kind_named(&document_fixed(), "Writing"));
    assert_eq!(writing.kind, "Writing");
    assert_eq!(writing.version, 1);
    // records, trash and versions; the `labels` part is written by the generic words, so it adds the part words
    assert_eq!(
        words(&writing),
        [
            "create",
            "delete",
            "get",
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply",
            "list",
            "restore",
            "update",
            "versions"
        ]
    );
    for (name, kind) in [
        ("name", "text"),
        ("content", "free-text"),
        ("author", "ref"),
    ] {
        assert_eq!(
            writing.fields.get(name).map(String::as_str),
            Some(kind),
            "{name}"
        );
    }
    // a read-only field is still readable
    assert!(writing.fields.contains_key("media-type"));
    assert_eq!(
        writing.fields.get("media-type").map(String::as_str),
        Some("choice")
    );
    let labels = &writing.parts["labels"];
    assert_eq!(labels.max, 32);
    assert_eq!(labels.fields.get("value").map(String::as_str), Some("text"));
    assert!(labels.ordered);
    assert!(writing.views.is_empty());
}

#[test]
fn the_sets_of_a_real_sheet_decide_the_words() {
    let message = offers_of(&kind_named(MESSAGE, "Message"));
    assert_eq!(words(&message), ["delete", "restore"]);
    let conversation = offers_of(&kind_named(MESSAGE, "Conversation"));
    assert_eq!(
        words(&conversation),
        ["create", "delete", "get", "list", "restore", "update"]
    );
    assert_eq!(
        conversation.fields.get("form").map(String::as_str),
        Some("choice")
    );
    let membership = offers_of(&kind_named(MESSAGE, "Membership"));
    assert!(membership.words.is_empty());
    assert!(!membership.fields.is_empty());
}

#[test]
fn changing_a_set_in_the_sheet_changes_the_words() {
    let sets = |list: &str| format!("sets = [{list}]");
    let one = |set: &str| format!("{{ set = \"{set}\", version = 1 }}");
    let cases = [
        (vec![], vec![]),
        (vec!["records"], vec!["create", "get", "list", "update"]),
        (vec!["records.read"], vec!["get", "list"]),
        (vec!["records.trash"], vec!["delete", "restore"]),
        (vec!["records.versions"], vec!["versions"]),
        (
            vec!["records", "records.read"],
            vec!["create", "get", "list", "update"],
        ),
    ];
    for (names, expected) in cases {
        let list = names.iter().map(|n| one(n)).collect::<Vec<_>>().join(", ");
        let offers = offers_of(&first(&with_kind(&sets(&list))));
        assert_eq!(words(&offers), expected, "{names:?}");
    }
}

#[test]
fn a_kind_that_gains_a_word_gains_it_in_the_offer_and_the_version_shows() {
    let before = offers_of(&first(&with_kind(
        "version = 1\nsets = [{ set = \"records\", version = 1 }]",
    )));
    let after = offers_of(&first(&with_kind(
        "version = 2\nsets = [{ set = \"records\", version = 1 }, { set = \"records.trash\", version = 1 }]",
    )));
    assert_eq!(before.version, 1);
    assert_eq!(after.version, 2);
    let gained: BTreeSet<_> = after.words.difference(&before.words).cloned().collect();
    assert_eq!(
        gained,
        BTreeSet::from(["delete".to_owned(), "restore".to_owned()])
    );
    assert!(before.words.is_subset(&after.words));
}

#[test]
fn a_native_only_part_is_read_but_not_written() {
    let with_records = |extra: &str| {
        part(extra).replacen(
            "[[kinds]]\n",
            "[[kinds]]\nsets = [{ set = \"records\", version = 1 }]\n",
            1,
        )
    };
    let open = offers_of(&first(&with_records("")));
    let closed = offers_of(&first(&with_records("native_only = true,")));
    assert_eq!(
        item_words(&open),
        [
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply"
        ]
    );
    assert_eq!(item_words(&closed), ["items"]);
    // only the words of the part differ
    let (open, closed) = (&open.parts["lines"], &closed.parts["lines"]);
    assert_eq!(
        (open.max, &open.fields, open.ordered),
        (closed.max, &closed.fields, closed.ordered)
    );
}

#[test]
fn a_part_offers_its_max_its_fields_and_its_order() {
    let offers = offers_of(&first(&part("")));
    let lines = &offers.parts["lines"];
    assert_eq!(lines.max, 5);
    assert_eq!(lines.fields.len(), 2);
    assert_eq!(lines.fields["text"], "text");
    assert_eq!(lines.fields["qty"], "int");
    assert!(lines.ordered);
}

#[test]
fn a_retired_field_is_not_offered() {
    let field = |extra: &str| {
        sheet(
            "",
            "version = 3",
            &[&format!("{{ name = \"old\", basic = \"text\"{extra} }}")],
            "",
        )
    };
    for (extra, offered) in [
        ("", true),
        (", retired_in = 2", false),
        (", retired_in = 3", false),
    ] {
        let offers = offers_of(&first(&field(extra)));
        assert_eq!(offers.fields.contains_key("old"), offered, "{extra}");
        assert!(offers.fields.contains_key("title"));
    }
}

#[test]
fn every_field_type_has_a_value_kind() {
    let all = [
        (FieldType::Text, "text"),
        (FieldType::FreeText, "free-text"),
        (FieldType::Int, "int"),
        (FieldType::Name, "name"),
        (FieldType::Bool, "bool"),
        (FieldType::Utc, "utc"),
        (FieldType::Date, "date"),
        (FieldType::Local, "local"),
        (FieldType::Real, "real"),
        (FieldType::Iri, "iri"),
        (FieldType::Ref, "ref"),
        (FieldType::Enum(vec!["a".into()]), "choice"),
        (FieldType::Object(ObjectKind::Place), "object"),
    ];
    // a variant added to `FieldType` without a row here fails to compile in `value_kind` (no wildcard) and, with the
    // exhaustive match below, here
    for (field_type, word) in &all {
        match field_type {
            FieldType::Text
            | FieldType::FreeText
            | FieldType::Int
            | FieldType::Name
            | FieldType::Bool
            | FieldType::Utc
            | FieldType::Date
            | FieldType::Local
            | FieldType::Real
            | FieldType::Iri
            | FieldType::Ref
            | FieldType::Enum(_)
            | FieldType::Object(_) => {}
        }
        assert_eq!(value_kind(field_type), *word);
        assert!(VALUE_KINDS.contains(word));
    }
    let used: BTreeSet<_> = all.iter().map(|(_, word)| *word).collect();
    assert_eq!(used, VALUE_KINDS.iter().copied().collect());
}

#[test]
fn the_same_source_gives_an_equal_value_in_a_stable_order() {
    let source = kind_named(&document_fixed(), "Writing");
    let (one, two) = (offers_of(&source), offers_of(&source));
    assert_eq!(one, two);
    let sorted: Vec<_> = one.words.iter().cloned().collect();
    let mut again = sorted.clone();
    again.sort();
    assert_eq!(sorted, again);
    let keys: Vec<_> = one.fields.keys().cloned().collect();
    let mut again = keys.clone();
    again.sort();
    assert_eq!(keys, again);
}

#[test]
fn an_empty_kind_does_not_panic() {
    let mut source = first(&with_kind(""));
    source.fields.clear();
    source.sets.clear();
    source.parts.clear();
    let offers = offers_of(&source);
    assert!(offers.words.is_empty() && offers.fields.is_empty() && offers.parts.is_empty());
    assert_eq!(offers.version, source.version);
}
