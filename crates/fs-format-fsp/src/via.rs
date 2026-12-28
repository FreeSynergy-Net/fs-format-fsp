//! The check of every `Sees::Via` against the kinds of the sheet, once all kinds are read.
//!
//! Pattern: Specification - one membership hop: the membership kind is a kind of the same sheet that is not itself seen
//! through another membership kind; every named field exists with its type (`of`, `who`, `on` references, `at`, `from`,
//! `until` date-times, `unless` a flag in the membership's read-only fields); the link and the container are one kind.

use crate::{Fault, FieldType, FspError, KindSource, Sees};

/// Check every `Via` and put the membership kind's NAME in place of its sheet key.
pub(crate) fn resolve(kinds: &mut [KindSource]) -> Result<(), FspError> {
    for at in 0..kinds.len() {
        if let Some(name) = check(kinds, at)?
            && let Sees::Via { membership, .. } = &mut kinds[at].sees
        {
            *membership = name;
        }
    }
    Ok(())
}

/// A `Via` comes only from a single `sees` entry, so its place is always entry 0.
fn place(at: usize, key: &str) -> String {
    format!("kinds[{at}].sees[0].{key}")
}

/// The field `name` of `kind` with the type `wanted` (`Bool`, `Utc`, `Ref`).
fn field(kind: &KindSource, name: &str, wanted: &FieldType, place: String) -> Result<(), FspError> {
    match kind.fields.iter().find(|f| f.name == name) {
        None => Err(FspError::new(Fault::SheetEntryUnknown, place)),
        Some(f) if f.field_type != *wanted => Err(FspError::new(Fault::SeesFieldTypeWrong, place)),
        Some(_) => Ok(()),
    }
}

/// The kind a reference field of `kind` points at (the field was checked to be a reference).
fn target<'a>(kind: &'a KindSource, name: &str) -> &'a str {
    kind.refs
        .iter()
        .find(|(field, _)| field == name)
        .map_or("", |(_, target)| target.as_str())
}

fn optional(
    kind: &KindSource,
    name: Option<&String>,
    wanted: &FieldType,
    place: String,
) -> Result<(), FspError> {
    name.map_or(Ok(()), |name| field(kind, name, wanted, place))
}

fn check(kinds: &[KindSource], at: usize) -> Result<Option<String>, FspError> {
    let record = &kinds[at];
    let Sees::Via {
        membership,
        link,
        who,
        on,
        at: time,
        from,
        until,
        unless,
    } = &record.sees
    else {
        return Ok(None);
    };
    let Some(stay) = kinds.iter().find(|k| k.key == *membership) else {
        return Err(FspError::new(Fault::SheetEntryUnknown, place(at, "by")));
    };
    if let Sees::Via {
        membership: next, ..
    } = &stay.sees
        && *next != stay.key
        && *next != stay.kind
    {
        return Err(FspError::new(Fault::SeesTwoHops, place(at, "by")));
    }
    field(stay, link, &FieldType::Ref, place(at, "of"))?;
    field(stay, who, &FieldType::Ref, place(at, "who"))?;
    let container = match on {
        Some(on) => {
            field(record, on, &FieldType::Ref, place(at, "on"))?;
            target(record, on)
        }
        None => record.kind.as_str(),
    };
    if target(stay, link) != container {
        let key = if on.is_some() { "on" } else { "of" };
        return Err(FspError::new(Fault::SeesContainerMismatch, place(at, key)));
    }
    optional(record, time.as_ref(), &FieldType::Utc, place(at, "at"))?;
    optional(stay, from.as_ref(), &FieldType::Utc, place(at, "from"))?;
    optional(stay, until.as_ref(), &FieldType::Utc, place(at, "until"))?;
    if let Some(flag) = unless {
        field(stay, flag, &FieldType::Bool, place(at, "unless"))?;
        if !stay.read_only.contains(flag) {
            return Err(FspError::new(
                Fault::SeesUnlessWritable,
                place(at, "unless"),
            ));
        }
    }
    Ok(Some(stay.kind.clone()))
}
