//! The check of every `Sees::Via` against the kinds of the sheet, once all kinds are read.
//!
//! Pattern: Specification - one membership hop: the membership kind is a kind of the same sheet that is not itself seen
//! through another membership kind; every named field exists with its type (`of`, `who`, `on` references, `at`, `from`,
//! `until` date-times, `unless` a flag in the membership's read-only fields); the link and the container are one kind.

use crate::{Fault, FieldType, FspError, KindSource, Sees};

/// Check every `Via` entry of every kind and put the membership kind's NAME in place of its sheet key (a membership kind of another sheet keeps
/// the name it was given: its fields are the host's to check, the reader holds one sheet).
pub(crate) fn resolve(kinds: &mut [KindSource]) -> Result<(), FspError> {
    for at in 0..kinds.len() {
        for entry in 0..kinds[at].sees.len() {
            if let Some(name) = check(kinds, at, entry)?
                && let Sees::Via { membership, .. } = &mut kinds[at].sees[entry]
            {
                *membership = name;
            }
        }
    }
    Ok(())
}

/// The place of a key of the `entry`-th `sees` entry.
fn place(at: usize, entry: usize, key: &str) -> String {
    format!("kinds[{at}].sees[{entry}].{key}")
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

fn check(kinds: &[KindSource], at: usize, entry: usize) -> Result<Option<String>, FspError> {
    let record = &kinds[at];
    let Sees::Via {
        module,
        membership,
        link,
        who,
        on,
        at: time,
        from,
        until,
        unless,
        ..
    } = &record.sees[entry]
    else {
        return Ok(None);
    };
    if module.is_some() {
        return check_other_sheet(record, at, entry, on.as_ref(), time.as_ref(), membership);
    }
    let Some(stay) = kinds.iter().find(|k| k.key == *membership) else {
        return Err(FspError::new(
            Fault::SheetEntryUnknown,
            place(at, entry, "by"),
        ));
    };
    let two_hops = stay.sees.iter().any(|other| {
        matches!(other, Sees::Via { membership: next, .. } if *next != stay.key && *next != stay.kind)
    });
    if two_hops {
        return Err(FspError::new(Fault::SeesTwoHops, place(at, entry, "by")));
    }
    field(stay, link, &FieldType::Ref, place(at, entry, "of"))?;
    field(stay, who, &FieldType::Ref, place(at, entry, "who"))?;
    let container = match on {
        Some(on) => {
            field(record, on, &FieldType::Ref, place(at, entry, "on"))?;
            target(record, on)
        }
        None => record.kind.as_str(),
    };
    if target(stay, link) != container {
        let key = if on.is_some() { "on" } else { "of" };
        return Err(FspError::new(
            Fault::SeesContainerMismatch,
            place(at, entry, key),
        ));
    }
    optional(
        record,
        time.as_ref(),
        &FieldType::Utc,
        place(at, entry, "at"),
    )?;
    optional(
        stay,
        from.as_ref(),
        &FieldType::Utc,
        place(at, entry, "from"),
    )?;
    optional(
        stay,
        until.as_ref(),
        &FieldType::Utc,
        place(at, entry, "until"),
    )?;
    if let Some(flag) = unless {
        field(stay, flag, &FieldType::Bool, place(at, entry, "unless"))?;
        if !stay.read_only.contains(flag) {
            return Err(FspError::new(
                Fault::SeesUnlessWritable,
                place(at, entry, "unless"),
            ));
        }
    }
    Ok(Some(stay.kind.clone()))
}

/// A membership kind of ANOTHER sheet: the reader checks the record's own side (`on` is a reference, `at` a date-time); the fields of the membership kind
/// and the match of the container are the host's to check, it holds both sheets.
fn check_other_sheet(
    record: &KindSource,
    at: usize,
    entry: usize,
    on: Option<&String>,
    time: Option<&String>,
    membership: &str,
) -> Result<Option<String>, FspError> {
    if let Some(on) = on {
        field(record, on, &FieldType::Ref, place(at, entry, "on"))?;
    }
    optional(record, time, &FieldType::Utc, place(at, entry, "at"))?;
    Ok(Some(membership.to_owned()))
}
