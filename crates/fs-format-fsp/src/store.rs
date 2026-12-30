//! Where the records of a kind live (`store`, `served_by`) and whether a record shows in a person's timeline (`in_timeline`).
//!
//! Pattern: Value Object + strict reader - two closed word sets, one pair rule, one flag with a default of `true`.
//!
//! `store` is `"host"` (the default: the host keeps a table and offers the generic records words) or `"none"` (the host
//! makes no table and no generic words); a kind with `store = "none"` is served by a host read word named in `served_by`.
//! The two keys come together: `served_by` without `store = "none"` and `store = "none"` without `served_by` are refused.

use toml::Value;

use crate::table::Section;
use crate::{Fault, FspError, KindSource, Policy, PolicyRule, WordSet};

/// The host read words that may serve a kind that has no table of its own (a closed list the host knows).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ServedBy {
    /// `person_feed`: the host's feed of what a person did, read from the activity log.
    PersonFeed,
}

impl ServedBy {
    /// The word of the sheet.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::PersonFeed => "person_feed",
        }
    }

    /// The host read word of a sheet word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "person_feed" => Some(Self::PersonFeed),
            _ => None,
        }
    }
}

/// Where the records of a kind live.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Store {
    /// `host` (also when the sheet says nothing): a table the host keeps, with the generic records words.
    Host,
    /// `none`: no table and no generic records words; the records are read through the named host word.
    ServedBy(ServedBy),
}

/// Reads `store`, `served_by` and `in_timeline` of one kind.
pub(crate) fn read(section: &mut Section) -> Result<(Store, bool), FspError> {
    let store = section.optional_text("store")?;
    let served = section.optional_text("served_by")?;
    let kept = match (store.as_deref(), served) {
        (None | Some("host"), None) => Store::Host,
        (Some("none"), Some(word)) => Store::ServedBy(
            ServedBy::from_word(&word)
                .ok_or_else(|| section.error(Fault::WordUnknown, "served_by"))?,
        ),
        (Some("none"), None) => return Err(section.error(Fault::StorePairBroken, "store")),
        (None | Some("host"), Some(_)) => {
            return Err(section.error(Fault::StorePairBroken, "served_by"));
        }
        (Some(_), _) => return Err(section.error(Fault::WordUnknown, "store")),
    };
    let in_timeline = match section.optional("in_timeline") {
        None => true,
        Some(Value::Boolean(flag)) => flag,
        Some(_) => return Err(section.error(Fault::TypeWrong, "in_timeline")),
    };
    Ok((kept, in_timeline))
}

/// The generic words a policy may name: a kind without a table has none of them.
const WRITE_WORDS: [&str; 3] = ["create", "update", "delete"];

/// A kind with `store = "none"` offers only `records.read` and no policy on a generic write word.
pub(crate) fn check_words(
    kind: &KindSource,
    policies: &[Policy],
    section: &Section,
) -> Result<(), FspError> {
    if kind.store == Store::Host {
        return Ok(());
    }
    if kind.sets.iter().any(|set| *set != WordSet::Read) {
        return Err(section.error(Fault::StoreNoneWithWords, "sets"));
    }
    // `absent` on such a word only says again what the kind already is: it stays allowed.
    let named = policies.iter().any(|policy| {
        matches!(&policy.rule, PolicyRule::Word { word, .. } if WRITE_WORDS.contains(&word.as_str()))
    });
    if named {
        return Err(section.error(Fault::StoreNoneWithWords, "words"));
    }
    Ok(())
}
