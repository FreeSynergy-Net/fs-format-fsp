//! The offers of an object kind, DERIVED from its sheet, never typed a second time.
//!
//! [`offers_of`] reads one [`KindSource`] and gives plain sets of strings: the words the kind offers, the fields a person may
//! read with their value kind, the owned parts with their own fields, and the view hints (empty today). The module host passes
//! these on to programs and the resolver matches what a component needs against them.
//!
//! The mapping from a word set of the sheet to the words it offers is ONE const table, [`SET_WORDS`]; the words of an owned
//! part are [`PART_WRITE_WORDS`] (written) and [`PART_READ_WORDS`] (read). The mapping from a field type to its value kind word is
//! [`value_kind`], a `match` without a wildcard, so a new [`FieldType`] does not compile until it is mapped.
//!
//! The function is pure: the same source gives an equal value, in the stable order of the sets.
//!
//! Pattern: Interpreter - a checked value read into another plain value; Value Object - the result is plain data.

use std::collections::{BTreeMap, BTreeSet};

use crate::{FieldData, FieldType, KindSource, PartSource, WordSet};

/// What a word set of a sheet offers, one row per set: `records` creates, updates and reads, `records.trash` deletes into the
/// trash and restores, `records.versions` lists the versions, `records.read` only reads. A word offered by two sets is offered
/// once. This is the ONLY table of the mapping.
pub const SET_WORDS: [(WordSet, &[&str]); 4] = [
    (WordSet::Records, &["create", "update", "get", "list"]),
    (WordSet::Trash, &["delete", "restore"]),
    (WordSet::Versions, &["versions"]),
    (WordSet::Read, &["get", "list"]),
];

/// The words every owned part offers for READING, also when only the module's own words write it.
pub const PART_READ_WORDS: [&str; 1] = ["items"];

/// The words of an owned part that WRITE it: offered for every part that is not `native_only`.
pub const PART_WRITE_WORDS: [&str; 4] = ["item.put", "item.move", "item.remove", "items_apply"];

/// The value kind words, in the vocabulary of the role registry.
pub const VALUE_KINDS: [&str; 13] = [
    "text",
    "free-text",
    "int",
    "bool",
    "utc",
    "local",
    "date",
    "real",
    "iri",
    "ref",
    "name",
    "choice",
    "object",
];

/// The value kind word of a field type. No wildcard: a new [`FieldType`] is a compile error here until it is mapped, and the
/// test `every_field_type_has_a_value_kind` lists every variant.
#[must_use]
pub const fn value_kind(field_type: &FieldType) -> &'static str {
    match field_type {
        FieldType::Text => "text",
        FieldType::FreeText => "free-text",
        FieldType::Int => "int",
        FieldType::Name => "name",
        FieldType::Bool => "bool",
        FieldType::Utc => "utc",
        FieldType::Date => "date",
        FieldType::Local => "local",
        FieldType::Real => "real",
        FieldType::Iri => "iri",
        FieldType::Ref => "ref",
        FieldType::Enum(_) => "choice",
        FieldType::Object(_) => "object",
    }
}

/// What one owned part offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartOffer {
    /// The most rows one record holds in the part.
    pub max: u32,
    /// The columns a person may read, with their value kind word.
    pub fields: BTreeMap<String, String>,
    /// Whether the rows have a hand order: every part has the `position` column the host adds, so this is `true` for every part.
    pub ordered: bool,
    /// The words this part offers: `items` when the kind has `Records` or `Read`; `item.put`, `item.move`, `item.remove` and
    /// `items_apply` only when the kind has `Records` and the part is not `native_only`. The kind-level `words` hold the union
    /// of the kind's own words and the words of every part.
    pub words: BTreeSet<String>,
    /// The columns of `fields` that only the module's own words write (the sheet's `read_only` of the part).
    pub read_only_fields: BTreeSet<String>,
}

/// What one kind offers, derived from its sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindOffers {
    /// The kind name.
    pub kind: String,
    /// The version of the description the offers were derived from; a narrowing is pinned to it.
    pub version: u32,
    /// The words offered: the words of its word sets and the words of its parts.
    pub words: BTreeSet<String>,
    /// The fields a person may read, with their value kind word.
    pub fields: BTreeMap<String, String>,
    /// The names of `fields` that only the module's own words write (the sheet's `read_only`); they stay readable.
    pub read_only_fields: BTreeSet<String>,
    /// The owned parts by name.
    pub parts: BTreeMap<String, PartOffer>,
    /// The view hints; empty until the sheet carries view-hint keys.
    pub views: BTreeSet<String>,
}

/// A field is offered unless the sheet retired it (the format refuses a `retired_in` above the kind version, so a retired
/// field is dropped in the version the offers are derived from). The sheet has no hidden or secret notion for a field:
/// `read_only` fields (only the module's own words write them) are readable and stay.
const fn readable(field: &FieldData) -> bool {
    field.history.retired_in.is_none()
}

fn field_map(fields: &[FieldData]) -> BTreeMap<String, String> {
    fields
        .iter()
        .filter(|field| readable(field))
        .map(|field| (field.name.clone(), value_kind(&field.field_type).to_owned()))
        .collect()
}

/// The names of `read_only` that are offered in `fields`.
fn read_only_of(read_only: &[String], fields: &BTreeMap<String, String>) -> BTreeSet<String> {
    read_only
        .iter()
        .filter(|name| fields.contains_key(*name))
        .cloned()
        .collect()
}

/// The words of one part. They follow the sets: reading needs `Records` or `Read`; writing needs `Records` and a part that is
/// not `native_only`, so a kind that only reads never offers a write word.
fn part_words(sets: &[WordSet], part: &PartSource) -> BTreeSet<String> {
    let writes = sets.contains(&WordSet::Records);
    let reads = writes || sets.contains(&WordSet::Read);
    let mut words = BTreeSet::new();
    if reads {
        words.extend(PART_READ_WORDS.iter().map(|word| (*word).to_owned()));
    }
    if writes && !part.native_only {
        words.extend(PART_WRITE_WORDS.iter().map(|word| (*word).to_owned()));
    }
    words
}

fn part_offer(sets: &[WordSet], part: &PartSource) -> PartOffer {
    let fields = field_map(&part.fields);
    PartOffer {
        max: part.max,
        read_only_fields: read_only_of(&part.read_only, &fields),
        fields,
        ordered: true,
        words: part_words(sets, part),
    }
}

fn words_of(source: &KindSource, parts: &BTreeMap<String, PartOffer>) -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    for (set, offered) in SET_WORDS {
        if source.sets.contains(&set) {
            words.extend(offered.iter().map(|word| (*word).to_owned()));
        }
    }
    for part in parts.values() {
        words.extend(part.words.iter().cloned());
    }
    words
}

/// The offers of `source`.
#[must_use]
pub fn offers_of(source: &KindSource) -> KindOffers {
    let parts: BTreeMap<String, PartOffer> = source
        .parts
        .iter()
        .map(|part| (part.name.clone(), part_offer(&source.sets, part)))
        .collect();
    let fields = field_map(&source.fields);
    KindOffers {
        kind: source.kind.clone(),
        version: source.version,
        words: words_of(source, &parts),
        read_only_fields: read_only_of(&source.read_only, &fields),
        fields,
        parts,
        views: BTreeSet::new(),
    }
}
