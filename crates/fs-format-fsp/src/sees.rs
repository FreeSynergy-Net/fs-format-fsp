//! Who sees a record of a kind beyond its owner: the closed shapes the host evaluates.
//!
//! Pattern: Value Object - a closed list; the sheet's `sees` entries are read into one of these shapes (`read_kind`, `via`, `sees_group`).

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
    /// A person sees a record when they are an EFFECTIVE member (nested groups walked) of the group that the record's CONTAINER names in its required,
    /// read-only reference `group` (the record itself is the container when `context` is `None`; otherwise `context` is the record's required,
    /// read-only reference to the container, one hop). With `at` (a date-time field of the record) the person sees only records inside their span in
    /// the group. Which members count, the span and the clauses on every read path are the host's rules.
    Group {
        /// The container's reference field to the group kind (kebab).
        group: String,
        /// The record's reference to the container; `None` when the record is the container itself.
        context: Option<String>,
        /// The record's date-time field compared with the member's span.
        at: Option<String>,
    },
    /// A rule no closed shape covers (`by = "self"`, `via = <field>`, more than one entry): the generic words serve the
    /// owner only, never wider; the module's own words serve the rest.
    Native,
}
