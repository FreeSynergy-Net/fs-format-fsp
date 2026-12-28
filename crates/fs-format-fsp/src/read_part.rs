//! Reading one `part` entry of a kind: its columns, `max`, the column attributes `unique` and `names`, and `one-of`.
//!
//! Pattern: Interpreter - one table walked once into one `PartSource`; the checks that need the whole kind (`names`)
//! are done by `crate::part_check` once the kind is read.
//!
//! A column reads like a kind field (name, `basic`, `required`, `read_only`, `label`) but has no `multiple` and no
//! `max`. The host adds `id`, `object` and `position` to every row, so a part or a column may not take those names.

use std::collections::HashSet;

use toml::Value;

use crate::read::checked_text;
use crate::read_field::column;
use crate::table::Section;
use crate::{
    ColumnNames, Fault, FieldType, FspError, MAX_ENTRIES, MAX_FIELDS, MAX_PART_ROWS, OneOf,
    PartSource, names,
};

/// The names the host adds to every part row itself.
pub(crate) const RESERVED: [&str; 3] = ["id", "object", "position"];

pub(crate) fn part(mut section: Section) -> Result<PartSource, FspError> {
    let name = checked_text(&mut section, "name", names::field_name)?;
    if RESERVED.contains(&name.as_str()) {
        return Err(section.error(Fault::FieldNameReserved, "name"));
    }
    let max = section
        .number("max", 1, i64::from(MAX_PART_ROWS))?
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| section.error(Fault::KeyMissing, "max"))?;
    let entries = section.sections("field", MAX_FIELDS)?;
    if entries.is_empty() {
        return Err(section.error(Fault::KeyMissing, "field"));
    }
    let mut part = PartSource {
        name,
        max,
        fields: Vec::new(),
        unique: Vec::new(),
        names: Vec::new(),
        refs: Vec::new(),
        read_only: Vec::new(),
        one_of: None,
        native_only: section.flag("native_only")?,
    };
    let mut seen = HashSet::new();
    for (at, mut entry) in entries.into_iter().enumerate() {
        for key in ["multiple", "max"] {
            if entry.has(key) {
                return Err(entry.error(Fault::MultipleUnsupported, key));
            }
        }
        let read = column(&mut entry, &RESERVED)?;
        let column_name = read.data.name.clone();
        if !seen.insert(column_name.clone()) {
            let place = format!("{}[{at}].name", section.place("field"));
            return Err(FspError::new(Fault::FieldNameTwice, place));
        }
        if entry.flag("unique")? {
            part.unique.push(column_name.clone());
        }
        if let Some(text) = entry.optional_text("names")? {
            let target = names_target(&entry, &text, &column_name)?;
            part.names.push(target);
        }
        entry.finish()?;
        if read.read_only {
            part.read_only.push(column_name.clone());
        }
        if let Some(target) = read.target {
            part.refs.push((column_name, target));
        }
        part.fields.push(read.data);
    }
    if section.has("one-of") {
        part.one_of = Some(one_of(section.section("one-of")?, &part)?);
    }
    section.finish()?;
    Ok(part)
}

/// `"<part>.<column>"` of the column `column`.
fn names_target(entry: &Section, text: &str, column: &str) -> Result<ColumnNames, FspError> {
    let invalid = |fault| entry.error(fault, "names");
    let (part, target) = text
        .split_once('.')
        .ok_or_else(|| invalid(Fault::NameInvalid))?;
    Ok(ColumnNames {
        column: column.to_owned(),
        part: names::field_name(part).map_err(invalid)?,
        target: names::field_name(target).map_err(invalid)?,
    })
}

fn one_of(mut section: Section, part: &PartSource) -> Result<OneOf, FspError> {
    let select = checked_text(&mut section, "select", names::field_name)?;
    let Some(chosen) = part.fields.iter().find(|f| f.name == select) else {
        return Err(section.error(Fault::OneOfSelectUnknown, "select"));
    };
    let FieldType::Enum(choices) = &chosen.field_type else {
        return Err(section.error(Fault::OneOfSelectNotEnum, "select"));
    };
    if !chosen.required {
        return Err(section.error(Fault::OneOfSelectNotRequired, "select"));
    }
    let groups_section = section.section("groups")?;
    section.finish()?;
    let (entries, place) = groups_section.into_entries();
    if let Some((key, _)) = entries.iter().find(|(key, _)| !choices.contains(key)) {
        return Err(FspError::new(
            Fault::OneOfWordUnknown,
            format!("{place}.{key}"),
        ));
    }
    let mut groups = Vec::new();
    for choice in choices {
        let Some((_, value)) = entries.iter().find(|(key, _)| key == choice) else {
            return Err(FspError::new(Fault::OneOfWordMissing, place));
        };
        let at = format!("{place}.{choice}");
        let columns = listed(value, &at)?;
        for column in &columns {
            let found = part.fields.iter().find(|f| f.name == *column);
            match found {
                Some(f) if *column != select && f.required => {
                    return Err(FspError::new(Fault::OneOfColumnRequired, at));
                }
                Some(_) if *column != select => {}
                _ => return Err(FspError::new(Fault::OneOfColumnUnknown, at)),
            }
        }
        groups.push((choice.clone(), columns));
    }
    Ok(OneOf { select, groups })
}

/// The kebab column names of one list of a `one-of`.
fn listed(value: &Value, place: &str) -> Result<Vec<String>, FspError> {
    let wrong = || FspError::new(Fault::TypeWrong, place);
    let Value::Array(items) = value else {
        return Err(wrong());
    };
    if items.len() > MAX_ENTRIES {
        return Err(FspError::new(Fault::TooMany, place));
    }
    items
        .iter()
        .map(|item| match item {
            Value::String(text) if text.len() <= crate::MAX_VALUE => {
                names::field_name(text).map_err(|fault| FspError::new(fault, place))
            }
            Value::String(_) => Err(FspError::new(Fault::ValueTooLong, place)),
            _ => Err(wrong()),
        })
        .collect()
}
