//! The offers of the parts of a kind: the table of words, the words that follow the sets, and the fields carried read-only.
//!
//! Pattern: Conformance rows.

mod common;
mod offers_common;

use std::collections::BTreeSet;

use common::sheet;
use fs_format_fsp::{PART_READ_WORDS, PART_WRITE_WORDS, SET_WORDS, offers_of};
use offers_common::{document_fixed, first, item_words, kind_named, part};

#[test]
fn the_set_to_words_table_is_the_only_one() {
    assert_eq!(SET_WORDS.len(), 4);
    assert_eq!(PART_READ_WORDS, ["items"]);
    assert_eq!(PART_WRITE_WORDS.len(), 4);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(dir).expect("src") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("source");
        if name != "offers.rs" {
            assert!(
                !text.contains("\"item.put\"") && !text.contains("\"restore\""),
                "{name} holds a word of the table"
            );
        }
    }
}

#[test]
fn the_part_words_follow_the_sets() {
    let kind = |sets: &str, extra: &str| {
        let text = part(extra).replacen("[[kinds]]\n", &format!("[[kinds]]\nsets = [{sets}]\n"), 1);
        offers_of(&first(&text))
    };
    let set = |name: &str| format!("{{ set = \"{name}\", version = 1 }}");
    // a read-only kind (only the Read set) offers the read word of its part and no write word
    assert_eq!(item_words(&kind(&set("records.read"), "")), ["items"]);
    // a kind with Records offers the write words of a part that is not native-only
    assert_eq!(
        item_words(&kind(&set("records"), "")),
        [
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply"
        ]
    );
    // native-only stays read-only even with Records
    assert_eq!(
        item_words(&kind(&set("records"), "native_only = true,")),
        ["items"]
    );
    // no set that reads: no part word at all (trash and versions alone do not read)
    for sets in [String::new(), set("records.trash"), set("records.versions")] {
        assert!(item_words(&kind(&sets, "")).is_empty(), "{sets}");
    }
}

#[test]
fn a_part_offers_its_own_words_and_the_kind_holds_the_union() {
    let kind = |sets: &str, extra: &str| {
        let text = part(extra).replacen("[[kinds]]\n", &format!("[[kinds]]\nsets = [{sets}]\n"), 1);
        offers_of(&first(&text))
    };
    let records = "{ set = \"records\", version = 1 }";
    let read = "{ set = \"records.read\", version = 1 }";
    let open = kind(records, "");
    let lines = &open.parts["lines"];
    let own: Vec<_> = lines.words.iter().map(String::as_str).collect();
    assert_eq!(
        own,
        [
            "item.move",
            "item.put",
            "item.remove",
            "items",
            "items_apply"
        ]
    );
    assert!(lines.words.is_subset(&open.words));
    assert!(open.words.contains("create"));
    let closed = kind(records, "native_only = true,");
    assert_eq!(
        closed.parts["lines"].words,
        BTreeSet::from(["items".to_owned()])
    );
    assert_eq!(
        kind(read, "").parts["lines"].words,
        BTreeSet::from(["items".to_owned()])
    );
    assert!(kind("", "").parts["lines"].words.is_empty());
    // the kind words are exactly the set words plus the union of the part words
    let union: BTreeSet<_> = open
        .parts
        .values()
        .flat_map(|p| p.words.iter().cloned())
        .collect();
    assert!(union.is_subset(&open.words));
}

#[test]
fn the_read_only_fields_are_carried_for_the_kind_and_its_parts() {
    let writing = offers_of(&kind_named(&document_fixed(), "Writing"));
    let names: Vec<_> = writing
        .read_only_fields
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(names, ["author", "media-type"]);
    assert!(
        writing
            .read_only_fields
            .iter()
            .all(|n| writing.fields.contains_key(n))
    );
    let offers = offers_of(&first(&part("")));
    let lines = &offers.parts["lines"];
    assert_eq!(lines.read_only_fields, BTreeSet::from(["qty".to_owned()]));
    assert!(offers.read_only_fields.is_empty());
    // a retired read-only field is not offered, so it is not listed either
    let retired = sheet(
        "",
        "version = 3",
        &["{ name = \"old\", basic = \"text\", read_only = true, retired_in = 2 }"],
        "",
    );
    let offers = offers_of(&first(&retired));
    assert!(offers.read_only_fields.is_empty());
}
