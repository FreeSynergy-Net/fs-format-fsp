//! The closed list of faults of an fsp file, each with a kebab code and its words.
//!
//! Pattern: Value Object - a closed list; the code and the words are derived from one table.

macro_rules! faults {
    ($($(#[$doc:meta])* $name:ident => $code:literal, $words:literal;)*) => {
        /// What is wrong with an fsp file.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Fault {
            $($(#[$doc])* $name,)*
        }

        impl Fault {
            /// The kebab code of the fault (`field-name-twice`).
            #[must_use]
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$name => $code,)*
                }
            }

            /// The fault in words.
            #[must_use]
            pub const fn words(self) -> &'static str {
                match self {
                    $(Self::$name => $words,)*
                }
            }
        }
    };
}

faults! {
    /// A `word_written` name that is no read-only field of the kind and no read-only column of one of its parts.
    WordWrittenInvalid => "word-written-invalid", "word_written names no read-only column";
    /// A `word_written` name given twice.
    WordWrittenTwice => "word-written-twice", "word_written name given twice";
    /// `format` is not the first key of the file.
    FormatNotFirst => "format-not-first", "format is not the first key";
    /// The file has a role other than the one asked for (a program file read as a module sheet, or the reverse).
    RoleWrong => "role-wrong", "file has another role than asked";
    /// A section of the other role: a program file with a module-only section, or a module file with a program-only one.
    SectionNotForRole => "section-not-for-role", "section is not for the role of this file";
    /// A path is not relative inside the package.
    PathInvalid => "path-invalid", "not a relative path inside the package";
    /// A `[[flow]]` description path is not under `flows/`.
    FlowPathOutside => "flow-path-outside", "flow description is not a file under flows/";
    /// A file a `[[flow]]` names is not in the package.
    FlowMissing => "flow-missing", "flow description file is not in the package";
    /// A module, a frontend, a flow or a component is named twice in a program file.
    NameTwice => "name-twice", "name given twice";
    /// No frontend of a program file has `start = true`.
    NoStartFrontend => "no-start-frontend", "no frontend with start = true";
    /// More than one frontend has `start = true`.
    SeveralStartFrontends => "several-start-frontends", "more than one frontend with start = true";
    /// The text is longer than the bound.
    TooLong => "too-long", "file too long";
    /// The text is not TOML.
    NotToml => "not-toml", "not TOML";
    /// A key the grammar does not know.
    KeyUnknown => "key-unknown", "unknown key";
    /// A required key is missing.
    KeyMissing => "key-missing", "missing key";
    /// A value has the wrong type.
    TypeWrong => "type-wrong", "wrong type of value";
    /// A text value is longer than the bound.
    ValueTooLong => "value-too-long", "value too long";
    /// A list has more entries than its bound.
    TooMany => "too-many", "too many entries";
    /// A name, key or word does not have its form.
    NameInvalid => "name-invalid", "not a valid name";
    /// A version or version requirement is not one.
    VersionInvalid => "version-invalid", "not a version";
    /// A number is outside what the key allows.
    NumberOutOfRange => "number-out-of-range", "number out of range";
    /// A word of a closed set that the set does not have.
    WordUnknown => "word-unknown", "word of no closed set";
    /// Two fields of one kind give one kebab name.
    FieldNameTwice => "field-name-twice", "two fields give one name";
    /// A field takes a name the host adds itself (`id`, `object`).
    FieldNameReserved => "field-name-reserved", "field name the host adds itself";
    /// Two kinds have one key or one object name.
    KindTwice => "kind-twice", "kind given twice";
    /// A capability is declared twice.
    CommandTwice => "command-twice", "command given twice";
    /// A module is required twice.
    ModuleTwice => "module-twice", "module required twice";
    /// A set is offered twice by one kind.
    SetTwice => "set-twice", "set given twice";
    /// A word has two policies in one kind.
    WordTwice => "word-twice", "word given twice";
    /// A choice word is listed twice.
    ChoiceTwice => "choice-twice", "choice given twice";
    /// A `basic` type the host does not hold (`mediaType` among them); it never falls back to text.
    BasicUnknown => "basic-unknown", "basic type the host does not hold";
    /// A `choice` field without `choices`.
    ChoicesMissing => "choices-missing", "choice without choices";
    /// `choices` on a field that is not a choice.
    ChoicesMisplaced => "choices-misplaced", "choices on a field that is no choice";
    /// `basic = "object"` names an object kind the format does not hold (`object = "..."`).
    ObjectUnknown => "object-unknown", "object kind the format does not hold";
    /// `object` on a field that is no object.
    ObjectMisplaced => "object-misplaced", "object on a field that is no object";
    /// A `multiple` field without `max`.
    MultipleWithoutMax => "multiple-without-max", "multiple without max";
    /// A `multiple` field with `required`, `read_only` or `target`, or of type `reference`; or `max` without `multiple`.
    MultipleUnsupported => "multiple-unsupported", "key a multiple field cannot have";
    /// A reference naming no field, a `target` on a field that is no reference, a reference without `target`.
    SheetEntryUnknown => "sheet-entry-unknown", "entry naming no fitting field";
    /// The flag of `sees` names a field that is not a flag.
    SeesFlagNotFlag => "sees-flag-not-flag", "sees flag is not a flag field";
    /// A field a membership rule names has the wrong type (a reference, a date-time or a flag is needed).
    SeesFieldTypeWrong => "sees-field-type-wrong", "sees field of the wrong type";
    /// The membership's link and the record's container (`on`, or the record's own kind) are different kinds.
    SeesContainerMismatch => "sees-container-mismatch", "sees link points at another kind than the container";
    /// The membership kind is itself seen through another membership kind (more than one hop).
    SeesTwoHops => "sees-two-hops", "sees through more than one membership";
    /// The `unless` flag of a membership rule is not in the membership kind's read-only fields.
    SeesUnlessWritable => "sees-unless-not-read-only", "sees unless flag is not read-only";
    /// `names` of a column names no column of a part of the kind, or the column itself.
    NamesTargetUnknown => "names-target-unknown", "names target is no other column of a part of the kind";
    /// A column with `names`, or its target, is not a text or name column.
    NamesColumnNotText => "names-column-not-text", "names column or its target is no text or name column";
    /// The target column of a `names` is not `unique`.
    NamesTargetNotUnique => "names-target-not-unique", "names target column is not unique";
    /// `select` of a `one-of` names no column of the part.
    OneOfSelectUnknown => "one-of-select-unknown", "one-of select names no column";
    /// `select` of a `one-of` names a column that is no choice.
    OneOfSelectNotEnum => "one-of-select-not-enum", "one-of select column is no choice";
    /// `select` of a `one-of` names a column that is not `required`: a row without a select word has no defined group.
    OneOfSelectNotRequired => "one-of-select-not-required", "one-of select column is not required";
    /// A key of `groups` of a `one-of` that is no choice of the select column.
    OneOfWordUnknown => "one-of-word-unknown", "one-of word is no choice of the select column";
    /// A choice of the select column without a key in the `one-of`.
    OneOfWordMissing => "one-of-word-missing", "one-of lacks a choice of the select column";
    /// A column listed in a `one-of` that is no other column of the part.
    OneOfColumnUnknown => "one-of-column-unknown", "one-of lists no other column of the part";
    /// A column listed in a `one-of` is `required`.
    OneOfColumnRequired => "one-of-column-required", "one-of lists a required column";
    /// `member-of` without `compare-key`: a member kind has no default way to compare names.
    CompareKeyMissing => "compare-key-missing", "member kind without compare-key";
    /// A `compare-key` that is none of `exact`, `case`, `root`.
    CompareKeyUnknown => "compare-key-unknown", "compare-key of no known word";
    /// `member-of` without `parent`.
    MemberOfWithoutParent => "member-of-without-parent", "member-of without parent";
    /// `parent` without `member-of`.
    ParentWithoutMemberOf => "parent-without-member-of", "parent without member-of";
    /// The parent names no field, or a field that is no reference.
    MemberParentNotReference => "member-parent-not-reference", "member parent is no reference field";
    /// The parent reference points at another kind than `member-of`.
    MemberParentTargetDiffers => "member-parent-target-differs", "member parent points at another kind than member-of";
    /// The parent field is not `required`.
    MemberParentNotRequired => "member-parent-not-required", "member parent is not required";
    /// The parent field is not `read_only`.
    MemberParentNotReadOnly => "member-parent-not-read-only", "member parent is not read-only";
    /// No `name-role`, or one naming no field of the kind.
    MemberNameRoleMissing => "member-name-role-missing", "member kind without a name-role field";
    /// The name-role field is not a required text or name field.
    MemberNameRoleType => "member-name-role-type", "name-role is no required text or name field";
    /// `format-role` names a field the kind does not have.
    MemberFormatRoleMissing => "member-format-role-missing", "format-role names no field of the kind";
    /// `format-role` names a field that is not a required text, name or choice field.
    MemberFormatRoleType => "member-format-role-type", "format-role is no required text, name or choice field";
    /// Kinds of one name space differ in their `format-role`.
    NameSpaceFormatRoleDiffers => "name-space-format-role-differs", "name space kinds differ in the format-role";
    /// The order-role names no field, or a field that is no integer.
    MemberOrderRoleType => "member-order-role-type", "order-role is no integer field";
    /// `unique-in-parent` lists a name that is no field of the kind.
    UniqueInParentUnknown => "unique-in-parent-unknown", "unique-in-parent lists no field of the kind";
    /// An empty `unique-in-parent`.
    UniqueInParentEmpty => "unique-in-parent-empty", "unique-in-parent is empty";
    /// `unique-in-parent` on a kind without `member-of`.
    UniqueInParentWithoutMember => "unique-in-parent-without-member", "unique-in-parent without member-of";
    /// `name-space` on a kind without `member-of`.
    NameSpaceWithoutMember => "name-space-without-member", "name-space without member-of";
    /// Kinds of one name space have different `member-of`.
    NameSpaceMemberOfDiffers => "name-space-member-of-differs", "name space kinds differ in member-of";
    /// Kinds of one name space have different `compare-key`.
    NameSpaceCompareKeyDiffers => "name-space-compare-key-differs", "name space kinds differ in compare-key";
    /// Kinds of one name space have different `unique-in-parent` fields.
    NameSpaceUniqueDiffers => "name-space-unique-differs", "name space kinds differ in unique-in-parent";
    /// Kinds of one name space have name-role fields of different types.
    NameSpaceNameRoleDiffers => "name-space-name-role-differs", "name space kinds differ in the type of the name-role";
    /// Different kinds of the sheet are members of each other in a cycle.
    MemberOfCycle => "member-of-cycle", "member-of between different kinds closes a cycle";
    /// A module's own command word is a catalog synonym of another word, which would shadow it.
    SheetWordIsSynonym => "sheet-word-is-synonym", "command word is a catalog synonym of another word";
    /// A `sees` entry of no known shape.
    SeesUnknown => "sees-unknown", "sees rule of no known shape";
    /// More `sees` entries than the format reads (four).
    SeesTooMany => "sees-too-many", "more sees entries than the format reads";
    /// A `sees` entry of the same closed shape stands twice.
    SeesEntryTwice => "sees-entry-twice", "sees entry stands twice";
    /// The same flag stands under both `Flag` (the whole record) and `FlagThrough` (a projection): the whole wins, so the second entry is dead.
    SeesFlagBoth => "sees-flag-both", "sees flag stands both whole and through a projection";
    /// `sees = [{ parent = true }]` on a kind without a `follows` field: there is no parent to take the sight from.
    SeesParentWithoutFollows => "sees-parent-without-follows", "sees parent needs a kind with a follows field";
    /// A set the host does not offer.
    SetUnknown => "set-unknown", "set the host does not offer";
    /// A set version the host does not offer.
    SetVersionUnknown => "set-version-unknown", "set version the host does not offer";
    /// A history key (`since`, `renamed_in`, `retired_in`) names a version above the kind's `version`.
    HistoryVersionAbove => "history-version-above", "history names a version above the kind version";
    /// A history key is out of order: `renamed_in` or `retired_in` is not above `since`.
    HistoryOrder => "history-order", "history versions are out of order";
    /// `was` without `renamed_in`, or `renamed_in` without `was`.
    RenameIncomplete => "rename-incomplete", "was and renamed_in come together";
    /// `was` names a field or column that is live (not retired) in the kind.
    WasCollides => "was-collides", "was names a live field";
    /// `default` on a field that is not `required`.
    DefaultWithoutRequired => "default-without-required", "default on a field that is not required";
    /// `default` on a field that joined in version 1: a default is for a required column added later (`since` above 1).
    DefaultWithoutSince => "default-without-since", "default on a field that joined in version 1";
    /// A history key on a `multiple` field (a part); history is for fields and part columns.
    HistoryOnMultiple => "history-on-multiple", "history key on a multiple field";
    /// `computed` names a word the host does not fill (the closed set today: `actor`).
    ComputedUnknown => "computed-unknown", "computed names a word the host does not fill";
    /// A `computed` column is not listed in `word_written` (a computed value is written by the module's own word only).
    ComputedNotWordWritten => "computed-not-word-written", "computed column is not word_written";
    /// A `computed` column is not `read_only` (two locks for one rule: a generic word must refuse it).
    ComputedNotReadOnly => "computed-not-read-only", "computed column is not read-only";
    /// A `computed = "actor"` column has a type that cannot hold an actor id (a text or name field does).
    ComputedTypeWrong => "computed-type-wrong", "computed column cannot hold the value";
    /// `on_gone` names a word the host does not know (the closed set today: `clear`).
    OnGoneUnknown => "on-gone-unknown", "on_gone names a word the host does not know";
    /// `on_gone` stands on a field that is not a reference.
    OnGoneNotRef => "on-gone-not-ref", "on_gone is only for a reference field";
    /// `follows` stands on a field that is not a reference.
    FollowsNotRef => "follows-not-ref", "follows is only for a reference field";
    /// `unique` on a field that is `multiple` or whose type is no scalar key (text, name, choice, integer, reference).
    FieldUniqueNotScalar => "field-unique-not-scalar", "unique needs a single text, name, choice, integer or reference field";
    /// `follows` stands on a reference that is not `required`.
    FollowsNotRequired => "follows-not-required", "follows needs a required reference";
    /// `follows` stands on a reference that is not `read_only`.
    FollowsNotReadOnly => "follows-not-read-only", "follows needs a read-only reference";
    /// `follows` names a parent kind that is not a kind of the same sheet.
    FollowsTargetOutside => "follows-target-outside", "follows needs a parent kind of the same sheet";
    /// A kind has two `follows` fields (at most one).
    FollowsTwice => "follows-twice", "a kind has at most one follows field";
    /// The `follows` of the kinds of a sheet make a circle (a kind follows itself, or A follows B and B follows A).
    FollowsCycle => "follows-cycle", "the follows of the kinds make a circle";
    /// `only_through` names no projection of the sheet, one that does not list the kind, or one that lets out a part or a computed column.
    FlagThroughProjection => "flag-through-projection", "only_through names no usable projection";
    /// `store = "none"` and `served_by` do not come together (one of the two keys alone).
    StorePairBroken => "store-pair-broken", "store none and served_by come together";
    /// A kind with `store = "none"` offers a generic records word: a set other than `records.read`, or a policy on `create`, `update` or `delete`.
    StoreNoneWithWords => "store-none-with-words", "a kind without a table offers no generic records word";
}
