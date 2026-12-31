//! The check of every `names` column attribute against the parts of its kind, once the whole kind is read.
//!
//! Pattern: Specification - a `names` points at ANOTHER column of a part of the same kind; both columns are text and
//! the target column is `unique`, so a name points at one row.

use crate::{ColumnNames, Fault, FieldType, FspError, KindSource, PartSource};

/// Check every `names` of the parts of `kind`; `place` is the key path of its `part` list (`kinds[0].part`).
pub(crate) fn check(kind: &KindSource, place: &str) -> Result<(), FspError> {
    for (at, part) in kind.parts.iter().enumerate() {
        for rule in &part.names {
            check_one(kind, part, rule).map_err(|fault| {
                let column = part.fields.iter().position(|f| f.name == rule.column);
                let column = column.unwrap_or_default();
                FspError::new(fault, format!("{place}[{at}].field[{column}].names"))
            })?;
        }
    }
    Ok(())
}

fn check_one(kind: &KindSource, part: &PartSource, rule: &ColumnNames) -> Result<(), Fault> {
    let target = kind
        .parts
        .iter()
        .find(|p| p.name == rule.part)
        .and_then(|p| {
            p.fields
                .iter()
                .find(|f| f.name == rule.target)
                .map(|f| (p, f))
        });
    let Some((target_part, target)) = target else {
        return Err(Fault::NamesTargetUnknown);
    };
    if target_part.name == part.name && rule.target == rule.column {
        return Err(Fault::NamesTargetUnknown);
    }
    let own = part.fields.iter().find(|f| f.name == rule.column);
    let is_text = |field_type: Option<&FieldType>| {
        matches!(field_type, Some(FieldType::Text | FieldType::Name))
    };
    if !is_text(own.map(|f| &f.field_type)) || !is_text(Some(&target.field_type)) {
        return Err(Fault::NamesColumnNotText);
    }
    if !target_part.unique.contains(&target.name) {
        return Err(Fault::NamesTargetNotUnique);
    }
    Ok(())
}
