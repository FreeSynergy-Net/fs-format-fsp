//! The member attributes of a kind: the kind is stored as members of a container kind, each with exactly one parent.
//!
//! Pattern: Value Object - plain checked data; the sheet only NAMES the compare-key words and the fields, it never folds,
//! compares or stores a name.
//!
//! What the host does with a [`Member`] (the sheet does none of it): the host keeps the compare key of a name STORED in a
//! key column with a unique index on (parent, key), or on (name space qualified by the module, parent, key) when
//! [`Member::name_space`] is set, so two racing creates cannot both pass, and the format of the root cannot change while
//! members exist; its move word re-checks `unique_in_parent` and the subtree cycle in the same unit as the parent write.
//! The name syntax, the name length after the fold and the nesting depth are the host's too.

/// How two member names are compared, a closed set of three words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompareKey {
    /// `exact`: two names are equal when they are equal after NFC. NFC does not remove zero-width characters and does not
    /// fold fullwidth forms, so this is no claim that look-alike names cannot coexist; the name check refuses the
    /// invisible ones.
    Exact,
    /// `case`: NFC, then the Unicode full case fold at a named Unicode version. The key is stored; a change of the
    /// Unicode version is a re-key, a reviewed step of its own.
    Case,
    /// `root`: the compare key of the root directory's PATH FORMAT (one per OS family, plus a portable one), not of the
    /// OS part that opens, measures and stores.
    Root,
}

impl CompareKey {
    /// The key of the sheet word (`exact`, `case`, `root`), or `None` for any other word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "exact" => Some(Self::Exact),
            "case" => Some(Self::Case),
            "root" => Some(Self::Root),
            _ => None,
        }
    }

    /// The sheet word of the key.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Case => "case",
            Self::Root => "root",
        }
    }
}

/// A kind stored as members of a container kind. Every field name is kebab and a field of the kind; the format checked
/// the types, so the host trusts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The container kind (`Folder`); may be the kind itself (a tree), or a kind outside the sheet.
    pub of: String,
    /// The one reference field that holds the parent: a `reference` to `of`, read-only, and required unless the kind is a member of ITSELF (a tree root is a parentless member of its own kind).
    pub parent: String,
    /// The `text` or `name` field, required, that names the member within its parent.
    pub name_role: String,
    /// The optional `integer` field the host uses for sparse order keys.
    pub order_role: Option<String>,
    /// The optional field (`text`, `name` or `choice`, required) that holds the PATH FORMAT of the root: the format cannot change while members exist.
    pub format_role: Option<String>,
    /// How names are compared.
    pub compare_key: CompareKey,
    /// The fields (normally the name-role field) that must be unique per parent, compared by `compare_key`; never empty
    /// when given, empty when the sheet has no `unique-in-parent`.
    pub unique_in_parent: Vec<String>,
    /// The name space word: member kinds of one sheet that name the same word share one name space per parent.
    pub name_space: Option<String>,
}
