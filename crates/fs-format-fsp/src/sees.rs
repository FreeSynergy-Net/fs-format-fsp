//! Who else sees a record of a kind: the closed shapes the host evaluates.
//!
//! Pattern: Value Object - plain checked data; the reader builds them, the host evaluates them.

/// Who may hold a membership for it to count in a `Via` entry (`holder = "..."`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    /// A human person: a group, a foreign account, an AI seat or an unknown holder gives no sight. The host decides from the person the `who` reference points at.
    Human,
}

/// One way a person other than the owner sees a record of a kind: the closed shapes the host evaluates. A kind lists at most four (`KindSource::sees`);
/// a person sees a record when ANY entry admits them (an empty list = the owner only; the owner always sees).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sees {
    /// Every person may refer to and read the records (no sheet key gives it today; a host may build it in code).
    Shared,
    /// Every person sees a record whose flag field (kebab name, a `flag` field of the kind) is set.
    Flag(String),
    /// The same flag, but a person other than the owner sees a flagged record ONLY as the fields of the named projection of the sheet (`only_through`);
    /// the generic words serve the owner only. The reader checks the projection (see `crate::through_check`); the host evaluates the sight.
    FlagThrough {
        /// The flag field (kebab, a `flag` field of the kind).
        flag: String,
        /// The projection (kebab, a `[projections.<name>]` of the sheet that lists this kind).
        projection: String,
    },
    /// A person sees a record through ONE membership record (one hop, the membership kind is a kind of the same sheet):
    /// a membership whose `link` points at the record's container and whose `who` is the person. With a time window
    /// (`at`, `from`, `until`, all three or none) the person sees only records whose `at` lies in the stay, unless the
    /// stay's `unless` flag is set. With `from` and `until` but no `at`, the stay must be IN FORCE NOW (the host's clock; an empty end is open). Every field name is kebab and checked by the format (existence, type, `unless`
    /// read-only); the host evaluates it at read time against its clock.
    Via {
        /// Another sheet (its module name, kebab) whose kind `membership` is: `Some` when the entry says `by = "<module>.<Kind>"`. The reader checks only
        /// the names and the record's own fields (`on`, `at`); the fields of that kind are checked by the host that holds both sheets. Intended: the
        /// effective-membership kind of the groups module, never the raw membership table.
        module: Option<String>,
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
        /// Who may hold the membership (`holder = "human"`); `None` = any holder the `who` reference can point at.
        holder: Option<Holder>,
    },
    /// A person sees a record when the record's PARENT (the kind of its `follows` field) is seen by them through the parent's own list
    /// (`sees = [{ parent = true }]`; the kind must have a `follows` field, at most one such entry). The reader only reads it; the meaning is the
    /// host's. A parent seen only through a projection gives no sight.
    Parent,
    /// A rule no closed shape covers (`by = "self"`, `via = <field>`): the generic words serve the owner only, never wider; the module's
    /// own words serve the rest. Several `Native` entries may stand (each is its own rule).
    Native,
}
