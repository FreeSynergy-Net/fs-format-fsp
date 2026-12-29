//! The group form of `sees`: `sees = [{ group = "<field>", context = "<field>", at = "<field>" }]`.
//!
//! Pattern: Interpreter + Specification - the entry is read kind-locally (`entry`), the references are checked against the kinds of the sheet once all
//! kinds are read (`resolve`). A record is seen by the EFFECTIVE members of the group that its container names in the required, read-only reference
//! `group`. The container is the record's own kind when `context` is absent, else the target of `context` (the record's required, read-only reference,
//! one hop). `at` is a date-time field of the record. What counts as a member, the span and the clauses on every read path are the host's rules.

use crate::read::checked_optional;
use crate::table::Section;
use crate::{Fault, FieldType, FspError, KindSource, Sees, names};

/// Reads one group entry of `sees` (kind-local checks: `context` and `at` are fields of THIS kind of the right type).
pub(crate) fn entry(mut entry: Section, kind: &KindSource) -> Result<Sees, FspError> {
    let group = crate::read::checked_text(&mut entry, "group", names::field_name)?;
    let context = checked_optional(&mut entry, "context", names::field_name)?;
    let at = checked_optional(&mut entry, "at", names::field_name)?;
    if let Some(name) = &context {
        locked_reference(kind, name, &entry.place("context"))?;
    }
    if let Some(name) = &at {
        match kind.fields.iter().find(|f| f.name == *name) {
            None => return Err(entry.error(Fault::SheetEntryUnknown, "at")),
            Some(f) if f.field_type != FieldType::Utc => {
                return Err(entry.error(Fault::SeesFieldTypeWrong, "at"));
            }
            Some(_) => {}
        }
    }
    entry.finish()?;
    Ok(Sees::Group { group, context, at })
}

/// The field `name` of `kind` is a reference that is required and read-only.
fn locked_reference(kind: &KindSource, name: &str, place: &str) -> Result<(), FspError> {
    let Some(field) = kind.fields.iter().find(|f| f.name == name) else {
        return Err(FspError::new(Fault::SheetEntryUnknown, place));
    };
    if field.field_type != FieldType::Ref {
        return Err(FspError::new(Fault::SeesFieldTypeWrong, place));
    }
    if !field.required || !kind.read_only.iter().any(|n| n == name) {
        return Err(FspError::new(Fault::SeesGroupNotLocked, place));
    }
    Ok(())
}

/// The kind a reference field of `kind` points at (the field was checked to be a reference).
fn target<'a>(kind: &'a KindSource, name: &str) -> Option<&'a str> {
    kind.refs
        .iter()
        .find(|(field, _)| field == name)
        .map(|(_, target)| target.as_str())
}

/// Checks every group entry against the kinds of the sheet: the container kind (a kind of the sheet) holds the required, read-only reference
/// `group`, and when that reference points at a kind of the sheet, that kind owns a group (`group` key).
pub(crate) fn resolve(kinds: &[KindSource]) -> Result<(), FspError> {
    for (at, record) in kinds.iter().enumerate() {
        let Sees::Group { group, context, .. } = &record.sees else {
            continue;
        };
        let place = format!("kinds[{at}].sees[0]");
        let container = match context {
            None => record,
            Some(name) => {
                let wanted = target(record, name).unwrap_or_default();
                match kinds.iter().find(|k| k.kind == wanted || k.key == wanted) {
                    Some(found) => found,
                    None => {
                        return Err(FspError::new(
                            Fault::SeesContainerMismatch,
                            format!("{place}.context"),
                        ));
                    }
                }
            }
        };
        locked_reference(container, group, &format!("{place}.group"))?;
        if let Some(wanted) = target(container, group)
            && let Some(owner) = kinds.iter().find(|k| k.kind == wanted || k.key == wanted)
            && owner.group.is_none()
        {
            return Err(FspError::new(
                Fault::SeesGroupTargetNotGroup,
                format!("{place}.group"),
            ));
        }
    }
    Ok(())
}
