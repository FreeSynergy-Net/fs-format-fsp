//! Reading one field of a kind: its kebab name, its type from `basic`, and whether it is a part (`multiple`).
//!
//! Pattern: Interpreter - one table walked once; the `basic` words map onto the closed field types and nothing else.
//!
//! `basic` maps: `integer` to `Int`, `name` to `Name` (a kebab name), `text` to `Text`, `multilineText` to `FreeText`, `dateTime` to `Utc`, `date` to `Date`, `localDateTime` to `Local`, `flag` to `Bool`, `choice` to an enum of
//! its `choices`, `object` to `Object` (the `object` key names a kind of the closed `ObjectKind` list), `reference` to `Ref` (with its `target`). Every other word, `mediaType` among them, is `basic-unknown`.
//! `unique = true` (a plain field of a kind only) is the key by which the host keeps one live record per value: text, name, choice, integer and
//! reference accept it; a `multiple` field or any other type is refused with `field-unique-not-scalar`.
//! The field's `label` is checked as a text key and not carried: the forms show it, the host builds no label.

use std::collections::HashSet;

use crate::history;
use crate::read::{checked_optional, checked_text};
use crate::table::Section;
use crate::{
    ComputedWord, Fault, FieldData, FieldHistory, FieldType, FspError, GoneWord, MAX_PART_ROWS,
    ObjectKind, PartSource, names,
};

/// The names the host adds to every table itself.
const RESERVED: [&str; 2] = ["id", "object"];

/// One field or part column as read: its data, `read_only` and the reference target.
pub(crate) struct Column {
    pub(crate) data: FieldData,
    pub(crate) read_only: bool,
    pub(crate) target: Option<String>,
}

/// One field as read: a plain field (with `read_only` and the reference target) or a part.
pub(crate) enum ReadField {
    /// A field of the kind's table.
    Plain {
        data: FieldData,
        read_only: bool,
        target: Option<String>,
        computed: Option<ComputedWord>,
        on_gone: Option<GoneWord>,
        follows: bool,
        unique: bool,
    },
    /// A `multiple` field: an owned part with one field `value`.
    Part(PartSource),
}

impl ReadField {
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Plain { data, .. } => &data.name,
            Self::Part(part) => &part.name,
        }
    }
}

fn basic(section: &mut Section) -> Result<FieldType, FspError> {
    let word = section.text("basic")?;
    let field_type = match word.as_str() {
        "integer" => FieldType::Int,
        "text" => FieldType::Text,
        "name" => FieldType::Name,
        "multilineText" => FieldType::FreeText,
        "dateTime" => FieldType::Utc,
        "date" => FieldType::Date,
        "localDateTime" => FieldType::Local,
        "flag" => FieldType::Bool,
        "reference" => FieldType::Ref,
        "choice" => FieldType::Enum(Vec::new()),
        "object" => FieldType::Object(object_kind(section)?),
        _ => return Err(section.error(Fault::BasicUnknown, "basic")),
    };
    if matches!(field_type, FieldType::Enum(_)) {
        return choices(section).map(FieldType::Enum);
    }
    if section.has("choices") {
        return Err(section.error(Fault::ChoicesMisplaced, "choices"));
    }
    if !matches!(field_type, FieldType::Object(_)) && section.has("object") {
        return Err(section.error(Fault::ObjectMisplaced, "object"));
    }
    Ok(field_type)
}

/// The `object` key of an object field: one kind of the closed list (`Place`, `Bounds`); a missing key is `key-missing`, any other word `object-unknown`.
fn object_kind(section: &mut Section) -> Result<ObjectKind, FspError> {
    let word = section.text("object")?;
    ObjectKind::from_word(&word).ok_or_else(|| section.error(Fault::ObjectUnknown, "object"))
}

fn choices(section: &mut Section) -> Result<Vec<String>, FspError> {
    let words = section.texts("choices")?;
    if words.is_empty() {
        return Err(section.error(Fault::ChoicesMissing, "choices"));
    }
    let mut seen = HashSet::new();
    for word in &words {
        names::choice(word).map_err(|fault| section.error(fault, "choices"))?;
        if !seen.insert(word.as_str()) {
            return Err(section.error(Fault::ChoiceTwice, "choices"));
        }
    }
    Ok(words)
}

/// The keys a kind field and a part column share: `name`, `basic` (with `choices`, `target`), `required`, `read_only`
/// and `label`. A name in `reserved` is refused.
pub(crate) fn column(section: &mut Section, reserved: &[&str]) -> Result<Column, FspError> {
    let name = checked_text(section, "name", names::field_name)?;
    if reserved.contains(&name.as_str()) {
        return Err(section.error(Fault::FieldNameReserved, "name"));
    }
    let field_type = basic(section)?;
    let is_reference = field_type == FieldType::Ref;
    let target = checked_optional(section, "target", names::object_name)?;
    if target.is_some() != is_reference {
        return Err(section.error(Fault::SheetEntryUnknown, "target"));
    }
    let required = section.flag("required")?;
    let read_only = section.flag("read_only")?;
    checked_optional(section, "label", names::text_key)?;
    let history = history::read(section, required)?;
    let data = FieldData {
        name,
        field_type,
        required,
        history,
    };
    Ok(Column {
        data,
        read_only,
        target,
    })
}

pub(crate) fn field(mut section: Section) -> Result<ReadField, FspError> {
    let Column {
        data,
        read_only,
        target,
    } = column(&mut section, &RESERVED)?;
    let computed = if section.has("computed") {
        let word = section.text("computed")?;
        Some(
            ComputedWord::from_word(&word)
                .ok_or_else(|| section.error(Fault::ComputedUnknown, "computed"))?,
        )
    } else {
        None
    };
    if computed.is_some() && !read_only {
        return Err(section.error(Fault::ComputedNotReadOnly, "computed"));
    }
    if computed.is_some() && !matches!(data.field_type, FieldType::Text | FieldType::Name) {
        return Err(section.error(Fault::ComputedTypeWrong, "computed"));
    }
    let on_gone = if section.has("on_gone") {
        if data.field_type != FieldType::Ref {
            return Err(section.error(Fault::OnGoneNotRef, "on_gone"));
        }
        let word = section.text("on_gone")?;
        Some(
            GoneWord::from_word(&word)
                .ok_or_else(|| section.error(Fault::OnGoneUnknown, "on_gone"))?,
        )
    } else {
        None
    };
    let follows = section.flag("follows")?;
    if follows {
        if data.field_type != FieldType::Ref {
            return Err(section.error(Fault::FollowsNotRef, "follows"));
        }
        if !data.required {
            return Err(section.error(Fault::FollowsNotRequired, "follows"));
        }
        if !read_only {
            return Err(section.error(Fault::FollowsNotReadOnly, "follows"));
        }
    }
    let multiple = section.flag("multiple")?;
    let unique = section.flag("unique")?;
    if unique
        && (multiple
            || !matches!(
                data.field_type,
                FieldType::Text
                    | FieldType::Name
                    | FieldType::Enum(_)
                    | FieldType::Int
                    | FieldType::Ref
            ))
    {
        return Err(section.error(Fault::FieldUniqueNotScalar, "unique"));
    }
    let max = section.number("max", 1, i64::from(MAX_PART_ROWS))?;
    let read = if multiple {
        if data.history != FieldHistory::default() {
            return Err(section.error(Fault::HistoryOnMultiple, "since"));
        }
        if data.field_type == FieldType::Ref || data.required || read_only || computed.is_some() {
            return Err(section.error(Fault::MultipleUnsupported, "multiple"));
        }
        let max = max
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| section.error(Fault::MultipleWithoutMax, "max"))?;
        let fields = vec![FieldData::required("value", data.field_type)];
        ReadField::Part(PartSource {
            name: data.name,
            max,
            fields,
            unique: Vec::new(),
            names: Vec::new(),
            refs: Vec::new(),
            read_only: Vec::new(),
            one_of: None,
            native_only: false,
        })
    } else {
        if max.is_some() {
            return Err(section.error(Fault::MultipleUnsupported, "max"));
        }
        ReadField::Plain {
            data,
            read_only,
            target,
            computed,
            on_gone,
            follows,
            unique,
        }
    };
    section.finish()?;
    Ok(read)
}
