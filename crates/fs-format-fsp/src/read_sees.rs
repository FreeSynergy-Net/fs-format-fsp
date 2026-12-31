//! Reading the `sees` of one kind: who sees a record (the owner, a flag, a flag only through a projection, a membership, the parent).
//!
//! Pattern: Interpreter - an array of tables walked once; each entry maps onto one closed shape of [`Sees`].

use toml::Value;

use crate::read::{checked_optional, checked_text};
use crate::table::Section;
use crate::{Fault, FieldType, FspError, Holder, KindSource, Sees, names};

/// The `sees` list of a kind: at most four entries, read as OR (a person sees a record when ANY entry admits them), each mapped onto one closed
/// shape. No entry of a closed shape stands twice, and one flag never stands under both `Flag` and `FlagThrough`. An empty or absent list is the owner only.
pub(crate) fn sees(section: &mut Section, kind: &KindSource) -> Result<Vec<Sees>, FspError> {
    // A table form (`sees = { via = "author" }`) is `type-wrong` here: the grammar has the array only.
    let entries = section.sections("sees", SEES_MOST + 1)?;
    if entries.len() > SEES_MOST {
        return Err(FspError::new(Fault::SeesTooMany, section.place("sees")));
    }
    let mut shapes: Vec<Sees> = Vec::new();
    for (at, entry) in entries.into_iter().enumerate() {
        let shape = sees_entry(entry, kind)?;
        let place = format!("{}[{at}]", section.place("sees"));
        if shape != Sees::Native && shapes.contains(&shape) {
            return Err(FspError::new(Fault::SeesEntryTwice, place));
        }
        let flag_both = |a: &Sees, b: &Sees| match (a, b) {
            (Sees::Flag(whole), Sees::FlagThrough { flag, .. })
            | (Sees::FlagThrough { flag, .. }, Sees::Flag(whole)) => whole == flag,
            _ => false,
        };
        if shapes.iter().any(|other| flag_both(other, &shape)) {
            return Err(FspError::new(Fault::SeesFlagBoth, place));
        }
        shapes.push(shape);
    }
    Ok(shapes)
}

/// The most `sees` entries of one kind.
pub const SEES_MOST: usize = 4;

fn sees_entry(mut entry: Section, kind: &KindSource) -> Result<Sees, FspError> {
    if entry.has("by") {
        return membership_rule(entry, kind);
    }
    if entry.has("parent") {
        // `{ parent = true }`: the record is seen by whoever the parent's own list admits; the kind must follow a parent (its `follows` field).
        if !entry.flag("parent")? {
            return Err(entry.error(Fault::SeesUnknown, "parent"));
        }
        if kind.follows.is_none() {
            return Err(entry.error(Fault::SeesParentWithoutFollows, "parent"));
        }
        entry.finish()?;
        return Ok(Sees::Parent);
    }
    if entry.has("via") {
        let via = checked_text(&mut entry, "via", names::field_name)?;
        if !kind.refs.iter().any(|(name, _)| *name == via) {
            return Err(entry.error(Fault::SheetEntryUnknown, "via"));
        }
        entry.finish()?;
        return Ok(Sees::Native);
    }
    let (pairs, place) = entry.into_entries();
    // `{ <flag> = true }`, or the same with `only_through = "<projection>"`: the flag sight that reaches a neighbour module only as that projection.
    let through = pairs.iter().find(|(key, _)| key == "only_through");
    let rest: Vec<_> = pairs
        .iter()
        .filter(|(key, _)| key != "only_through")
        .collect();
    let [(key, Value::Boolean(true))] = rest.as_slice() else {
        return Err(FspError::new(Fault::SeesUnknown, place));
    };
    let place_key = format!("{place}.{key}");
    let name = names::field_name(key).map_err(|fault| FspError::new(fault, place_key.clone()))?;
    match kind.fields.iter().find(|f| f.name == name) {
        None => return Err(FspError::new(Fault::SheetEntryUnknown, place_key)),
        Some(f) if f.field_type != FieldType::Bool => {
            return Err(FspError::new(Fault::SeesFlagNotFlag, place_key));
        }
        Some(_) => {}
    }
    let Some((_, value)) = through else {
        return Ok(Sees::Flag(name));
    };
    let place_through = format!("{place}.only_through");
    let Value::String(text) = value else {
        return Err(FspError::new(Fault::TypeWrong, place_through));
    };
    let projection =
        names::kebab(text).map_err(|fault| FspError::new(fault, place_through.clone()))?;
    Ok(Sees::FlagThrough {
        flag: name,
        projection,
    })
}

/// `{ by = "self", who }` is `Native`; `{ by = <membership kind key>, of, who, on?, at?, from?, until?, unless? }` is a
/// `Via` whose fields `crate::via` checks against the kinds once all are read (the membership kind key stays in
/// `membership` until then).
fn membership_rule(mut entry: Section, kind: &KindSource) -> Result<Sees, FspError> {
    let by_text = entry.text("by")?;
    // `by = "<module>.<Kind>"`: a membership kind of ANOTHER sheet (the module name in kebab, the kind in object-name form)
    let (module, by) = match by_text.split_once('.') {
        Some((module, kind_name)) => (
            Some(names::kebab(module).map_err(|f| entry.error(f, "by"))?),
            names::object_name(kind_name).map_err(|f| entry.error(f, "by"))?,
        ),
        None => (
            None,
            names::kebab(&by_text).map_err(|f| entry.error(f, "by"))?,
        ),
    };
    if by == "self" && module.is_none() {
        let who = checked_text(&mut entry, "who", names::field_name)?;
        if !kind.fields.iter().any(|f| f.name == who) {
            return Err(entry.error(Fault::SheetEntryUnknown, "who"));
        }
        entry.finish()?;
        return Ok(Sees::Native);
    }
    let link = checked_text(&mut entry, "of", names::field_name)?;
    let who = checked_text(&mut entry, "who", names::field_name)?;
    let mut optional = |key| checked_optional(&mut entry, key, names::field_name);
    let (on, at, from, until, unless) = (
        optional("on")?,
        optional("at")?,
        optional("from")?,
        optional("until")?,
        optional("unless")?,
    );
    // a window is `from` and `until` (the stay), checked against the record's `at`, or against the host's clock when there is no `at` (in force now)
    let window = [("from", &from), ("until", &until)];
    let given = at.is_some() || unless.is_some() || window.iter().any(|(_, v)| v.is_some());
    if let Some((key, _)) = window.iter().find(|(_, v)| given && v.is_none()) {
        return Err(entry.error(Fault::KeyMissing, key));
    }
    let holder = match entry.optional_text("holder")? {
        None => None,
        Some(word) if word == "human" => Some(Holder::Human),
        Some(_) => return Err(entry.error(Fault::SeesUnknown, "holder")),
    };
    entry.finish()?;
    Ok(Sees::Via {
        module,
        membership: by,
        link,
        who,
        on,
        at,
        from,
        until,
        unless,
        holder,
    })
}
