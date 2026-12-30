//! The kinds a sheet hands to the object host: field types, fields, parts, who sees a record, which word sets it offers,
//! and how far an AI may act on it.
//!
//! Pattern: Value Object - plain checked data; the object host builds its tables from these values and reads no sheet.

use crate::FieldHistory;
use crate::part::{ColumnNames, OneOf};

/// The closed set of field types a sheet may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldType {
    /// Text.
    Text,
    /// Text that a person wrote.
    FreeText,
    /// A whole number.
    Int,
    /// A kebab name (`step-1`): the host checks every value with [`crate::is_name_value`], that is
    /// `fs_core_value::check_kebab` (at most `KEBAB_WORD_MAX` = 63 bytes), the one rule of every name.
    Name,
    /// 0 or 1.
    Bool,
    /// Milliseconds since 1970-01-01T00:00:00Z.
    Utc,
    /// A calendar day (`basic = "date"`): the wire text is exactly `YYYY-MM-DD`; the host judges the value.
    Date,
    /// A wall-clock moment with no zone (`basic = "localDateTime"`): the wire text is exactly `YYYY-MM-DDTHH:MM:SS`;
    /// the host judges the value.
    Local,
    /// A finite floating-point number.
    Real,
    /// An absolute IRI.
    Iri,
    /// The id of another object.
    Ref,
    /// One of a fixed list of words.
    Enum(Vec<String>),
}

/// One field of a kind or part, as the sheet says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldData {
    /// The field name, a kebab word (`joined-at`).
    pub name: String,
    /// The type.
    pub field_type: FieldType,
    /// A required field must be given at create.
    pub required: bool,
    /// The version it joined in, its default, its rename and its retirement.
    pub history: FieldHistory,
}

impl FieldData {
    /// A required field.
    #[must_use]
    pub fn required(name: &str, field_type: FieldType) -> Self {
        Self {
            name: name.to_owned(),
            field_type,
            required: true,
            history: FieldHistory::default(),
        }
    }

    /// An optional field.
    #[must_use]
    pub fn optional(name: &str, field_type: FieldType) -> Self {
        Self {
            name: name.to_owned(),
            field_type,
            required: false,
            history: FieldHistory::default(),
        }
    }
}

/// An owned part of a kind: its fields (columns) and how many rows one record may hold. A `multiple` field of a sheet is
/// a part named as the field, with one required field `value`; a `part` entry of a sheet declares several columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSource {
    /// The part name (kebab).
    pub name: String,
    /// The most rows per record.
    pub max: u32,
    /// The fields of one row (the host adds `id`, `object` and `position`).
    pub fields: Vec<FieldData>,
    /// Columns (kebab) whose value is unique among the rows of one container (`unique = true`).
    pub unique: Vec<String>,
    /// Columns that name a column of a part of the same kind (the restriction, checked by the format).
    pub names: Vec<ColumnNames>,
    /// Reference columns (kebab) and the kind each points at.
    pub refs: Vec<(String, String)>,
    /// Columns only the module's own words write.
    pub read_only: Vec<String>,
    /// The `one-of` rule over the columns, if the sheet gives one.
    pub one_of: Option<OneOf>,
    /// Only the module's own words write this part (`native_only = true`); the host refuses every generic word that writes it.
    /// The format reads the flag and has no other rule for it.
    pub native_only: bool,
}

/// Who sees a record of a kind beyond its owner: the closed shapes the host evaluates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sees {
    /// The owner only (no `sees` key, or an empty list).
    Owner,
    /// Every person may refer to and read the records (no sheet key gives it today; a host may build it in code).
    Shared,
    /// Every person sees a record whose flag field (kebab name, a `flag` field of the kind) is set.
    Flag(String),
    /// A person sees a record through ONE membership record (one hop, the membership kind is a kind of the same sheet):
    /// a membership whose `link` points at the record's container and whose `who` is the person. With a time window
    /// (`at`, `from`, `until`, all three or none) the person sees only records whose `at` lies in the stay, unless the
    /// stay's `unless` flag is set. Every field name is kebab and checked by the format (existence, type, `unless`
    /// read-only); the host evaluates it at read time against its clock.
    Via {
        /// The membership kind (its kind name, `Membership`).
        membership: String,
        /// The membership's reference to the container (`conversation`, sheet key `of`).
        link: String,
        /// The membership's reference to the person (`person`, sheet key `who`).
        who: String,
        /// The record's reference to the container (`context`); `None` when the record is the container itself.
        on: Option<String>,
        /// The record's time field (`sent`), compared with the stay.
        at: Option<String>,
        /// The membership's start time field (`joined-at`).
        from: Option<String>,
        /// The membership's end time field (`left-at`); an empty end is an open stay.
        until: Option<String>,
        /// The membership's flag that lifts the window (`shared-history`); always in the membership's `read_only`.
        unless: Option<String>,
    },
    /// A rule no closed shape covers (`by = "self"`, `via = <field>`, more than one entry): the generic words serve the
    /// owner only, never wider; the module's own words serve the rest.
    Native,
}

/// The closed set of generic word sets a kind may offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WordSet {
    /// `records`: create, update, delete and the reads.
    Records,
    /// `records.trash`: trash, restore, purge.
    Trash,
    /// `records.versions`: the versions of a record.
    Versions,
    /// `records.read`: the reads only.
    Read,
}

impl WordSet {
    /// The set of the sheet word, version 1.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "records" => Some(Self::Records),
            "records.trash" => Some(Self::Trash),
            "records.versions" => Some(Self::Versions),
            "records.read" => Some(Self::Read),
            _ => None,
        }
    }
}

/// How far an AI-origin act may go on a kind: the ceiling the host enforces against the origin of a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AiAccess {
    /// `no`: no AI-origin act at all (also when the sheet says nothing).
    No,
    /// `read`: AI-origin reads only; an AI-origin write is refused.
    Read,
    /// `write`: AI-origin reads and writes.
    Write,
}

impl AiAccess {
    /// The ceiling of the sheet word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "no" => Some(Self::No),
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            _ => None,
        }
    }
}

/// One kind in a sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindSource {
    /// The kind name the host builds and references point at (`Conversation`, the sheet's `object`).
    pub kind: String,
    /// The sheet's key of the kind (`conversations`), the first part of its command keys.
    pub key: String,
    /// The version of this description (`version`, at least 1; [`KIND_VERSION`](crate::KIND_VERSION) when the sheet says
    /// nothing). A column change raises it; the fields' history keys say what changed in which version.
    pub version: u32,
    /// The container kind under which the rows of this kind have a hand order (`ordered_in`); the host then adds the
    /// columns `parent` and `rank` itself.
    pub ordered_in: Option<String>,
    /// The field that names a record (kebab, the sheet's `names`).
    pub title: String,
    /// The text key of the kind's label.
    pub label: Option<String>,
    /// The fields (the host adds `id` and `object`).
    pub fields: Vec<FieldData>,
    /// The owned parts.
    pub parts: Vec<PartSource>,
    /// Reference fields (kebab) and the kind each points at, which may lie outside the sheet.
    pub refs: Vec<(String, String)>,
    /// Fields only the module's own words write.
    pub read_only: Vec<String>,
    /// The read-only columns the module's OWN word may write (`word_written`): a subset of `read_only` and of the part
    /// columns marked `read_only` (a part column is `<part>-*-<column>`). A generic word still refuses them.
    pub word_written: Vec<String>,
    /// The columns the HOST fills from the stamp of the call (`computed`), each with the word that names its source; every one is also in
    /// `word_written`. A caller or module that gives such a column is refused by the host.
    pub computed: Vec<(String, ComputedWord)>,
    /// The reference fields (`on_gone`) and how the column reads while the record it points at is in the trash, purged or not visible to the reader.
    pub on_gone: Vec<(String, GoneWord)>,
    /// The ONE reference field (`follows = true`; required, read-only, pointing at a kind of the same sheet) by which a record FOLLOWS its parent. While the
    /// parent is in the trash, purged or not visible, the host READS the record as absent (no write); it shows again on a restore. After a PURGE the host's own
    /// sweep removes the followers: that is an act of the host, not part of the unit of a word, and it is the host's rule, not this reader's.
    pub follows: Option<String>,
    /// The fields with `unique = true`: the host keeps at most one live record of this kind per value of each of them. The scope comes from the sight of the kind: per OWNER for an owner-only kind, global for a shared kind (a trashed record keeps its
    /// value taken until purge; that is the host's rule, not this reader's). Scalar fields only (see `field-unique-not-scalar`).
    pub unique: Vec<String>,
    /// The host keeps at most one live record of this kind per owner (`one_per_owner`).
    pub one_per_owner: bool,
    /// Where the records live (`store`, `served_by`): the host's table, or none and a host read word.
    pub store: crate::Store,
    /// Whether a record of this kind may show in a person's timeline (`in_timeline`, default true; a kind that never does says `false`).
    pub in_timeline: bool,
    /// Who sees a record.
    pub sees: Sees,
    /// The generic word sets offered.
    pub sets: Vec<WordSet>,
    /// The AI ceiling.
    pub ai_access: AiAccess,
    /// The kinds this one extends (`Profile`).
    pub extends: Vec<String>,
    /// The forms that show it (`documents@1.0.0`).
    pub forms: Vec<String>,
    /// The member attributes, when the kind is stored as members of a container kind.
    pub member: Option<crate::Member>,
}

/// Where a computed column gets its value: a CLOSED set of words of the host; a new word comes with a host release.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ComputedWord {
    /// The actor id of the caller, taken from the stamp of the door.
    Actor,
}

impl ComputedWord {
    /// The word as the sheet writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Actor => "actor",
        }
    }

    /// The word of the sheet, if the host knows it.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "actor" => Some(Self::Actor),
            _ => None,
        }
    }
}

/// What the host shows in a reference column when the record it points at is gone: a CLOSED set of words of the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GoneWord {
    /// A READ rule: the column reads empty while the record it points at is in the trash, purged or not visible to the reader. The stored id stays and
    /// shows again when the pointed record is restored; nothing is written at trash time. The owning record stays live. A `required` reference may read empty while its target is gone; it is never WRITTEN empty (`required` governs the write, `on_gone` the read).
    Clear,
}

impl GoneWord {
    /// The word as the sheet writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Clear => "clear",
        }
    }

    /// The word of the sheet, if the host knows it.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "clear" => Some(Self::Clear),
            _ => None,
        }
    }
}
