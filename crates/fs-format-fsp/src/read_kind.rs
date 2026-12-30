//! Reading one `[[kinds]]` entry: its fields and parts, `sees`, `sets`, `ai_access` and its word policies.
//!
//! Pattern: Interpreter - one table walked once; `sees` maps onto the closed shapes, the rest onto `Native`.
//!
//! `sees` is an array of tables. No key or an empty array is `Owner`. One entry `{ <flag> = true }` is `Flag` and must
//! name a `flag` field of the kind. One entry `{ by = <membership kind key>, of, who, ... }` is `Via` (checked across
//! the kinds by `crate::via`). `Native` (owner only on the generic words, never wider) is what is left: one entry
//! `{ by = "self", who }`, one entry `{ via = <reference field> }`, and more than one entry.

use std::collections::HashSet;

use crate::history;
use crate::part_check;
use crate::read::{checked_optional, checked_text, checked_texts};
use crate::read_command::expect_revision;
use crate::read_field::{ReadField, field};
use crate::read_member;
use crate::read_part::part;
use crate::table::Section;
use crate::{
    AiAccess, Fault, FspError, KIND_VERSION, KindSource, MAX_ENTRIES, MAX_FIELDS, Policy,
    PolicyRule, Sees, names,
};

pub(crate) fn kind(mut section: Section) -> Result<(KindSource, Vec<Policy>), FspError> {
    let key = checked_text(&mut section, "kind", names::kebab)?;
    let object = checked_text(&mut section, "object", names::object_name)?;
    let label = checked_optional(&mut section, "label", names::text_key)?;
    let ai_access = match section.optional_text("ai_access")? {
        None => AiAccess::No,
        Some(word) => AiAccess::from_word(&word)
            .ok_or_else(|| section.error(Fault::WordUnknown, "ai_access"))?,
    };
    let (store, in_timeline) = crate::store::read(&mut section)?;
    let title = checked_text(&mut section, "names", names::field_name)?;
    let mut read = section
        .sections("field", MAX_FIELDS)?
        .into_iter()
        .map(field)
        .collect::<Result<Vec<_>, _>>()?;
    let field_count = read.len();
    let parts = section.sections("part", MAX_FIELDS)?;
    if read.len() + parts.len() > MAX_FIELDS {
        return Err(section.error(Fault::TooMany, "part"));
    }
    for entry in parts {
        read.push(ReadField::Part(part(entry)?));
    }
    let mut seen = HashSet::new();
    if let Some(at) = read.iter().position(|f| !seen.insert(f.name().to_owned())) {
        let place = if at < field_count {
            format!("{}[{at}].name", section.place("field"))
        } else {
            format!("{}[{}].name", section.place("part"), at - field_count)
        };
        return Err(FspError::new(Fault::FieldNameTwice, place));
    }
    let mut source = KindSource {
        kind: object,
        key: key.clone(),
        version: section
            .number("version", 1, i64::from(u32::MAX))?
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(KIND_VERSION),
        ordered_in: checked_optional(&mut section, "ordered_in", names::object_name)?,
        title,
        label,
        fields: Vec::new(),
        parts: Vec::new(),
        refs: Vec::new(),
        read_only: Vec::new(),
        word_written: Vec::new(),
        computed: Vec::new(),
        on_gone: Vec::new(),
        follows: None,
        unique: Vec::new(),
        one_per_owner: section.flag("one_per_owner")?,
        store,
        in_timeline,
        sees: Sees::Owner,
        sets: crate::read_sets::sets(&mut section)?,
        ai_access,
        extends: checked_texts(
            &mut section,
            "extends",
            names::object_name,
            Fault::KindTwice,
        )?,
        forms: checked_texts(
            &mut section,
            "forms",
            names::form_reference,
            Fault::KindTwice,
        )?,
        member: None,
    };
    let followers = spread(&mut source, read);
    if followers.len() > 1 {
        return Err(section.error(Fault::FollowsTwice, "field"));
    }
    source.follows = followers.into_iter().next();
    // A kind that extends another takes a missing title from its parent (the host checks it after `extends`); any other kind declares its title.
    if source.extends.is_empty() && !source.fields.iter().any(|f| f.name == source.title) {
        return Err(section.error(Fault::SheetEntryUnknown, "names"));
    }
    part_check::check(&source, &section.place("part"))?;
    history::check(&source.fields, source.version, &section.place("field"))?;
    for (at, part) in source.parts.iter().enumerate() {
        history::check(
            &part.fields,
            source.version,
            &format!("{}[{at}].field", section.place("part")),
        )?;
    }
    source.word_written = crate::read_written::read(&mut section, &source)?;
    if source
        .computed
        .iter()
        .any(|(name, _)| !source.word_written.contains(name))
    {
        return Err(section.error(Fault::ComputedNotWordWritten, "field"));
    }
    close(source, section, &key)
}

/// The last keys of a kind: who sees it, its membership and its word policies; then nothing may be left in the table.
fn close(
    mut source: KindSource,
    mut section: Section,
    key: &str,
) -> Result<(KindSource, Vec<Policy>), FspError> {
    source.member = read_member::read(&mut section, &source)?;
    source.sees = crate::read_sees::sees(&mut section, &source)?;
    let policies = policies(&mut section, key)?;
    crate::store::check_words(&source, &policies, &section)?;
    section.finish()?;
    Ok((source, policies))
}

/// Sorts the fields as read into the lists of the kind: parts, read-only names, reference targets, computed columns and the plain fields.
fn spread(source: &mut KindSource, read: Vec<ReadField>) -> Vec<String> {
    let mut followers = Vec::new();
    for item in read {
        match item {
            ReadField::Part(part) => source.parts.push(part),
            ReadField::Plain {
                data,
                read_only,
                target,
                computed,
                on_gone,
                follows,
                unique,
            } => {
                if let Some(word) = computed {
                    source.computed.push((data.name.clone(), word));
                }
                if follows {
                    followers.push(data.name.clone());
                }
                if unique {
                    source.unique.push(data.name.clone());
                }
                if let Some(word) = on_gone {
                    source.on_gone.push((data.name.clone(), word));
                }
                if read_only {
                    source.read_only.push(data.name.clone());
                }
                if let Some(target) = target {
                    source.refs.push((data.name.clone(), target));
                }
                source.fields.push(data);
            }
        }
    }
    followers
}

fn policies(section: &mut Section, kind: &str) -> Result<Vec<Policy>, FspError> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for mut entry in section.sections("words", MAX_ENTRIES)? {
        let word = checked_text(&mut entry, "word", names::kebab)?;
        if !seen.insert(word.clone()) {
            return Err(entry.error(Fault::WordTwice, "word"));
        }
        let human_only = entry.flag("human_only")?;
        let expect_revision = expect_revision(&mut entry)?;
        let ask = checked_optional(&mut entry, "ask", names::text_key)?;
        entry.finish()?;
        let rule = PolicyRule::Word {
            word,
            human_only,
            expect_revision,
            ask,
        };
        out.push(Policy {
            kind: kind.to_owned(),
            rule,
        });
    }
    for mut entry in section.sections("absent", MAX_ENTRIES)? {
        let word = checked_text(&mut entry, "function", names::kebab)?;
        if !seen.insert(word.clone()) {
            return Err(entry.error(Fault::WordTwice, "function"));
        }
        let reason = checked_text(&mut entry, "reason", names::text_key)?;
        entry.finish()?;
        let rule = PolicyRule::Absent { word, reason };
        out.push(Policy {
            kind: kind.to_owned(),
            rule,
        });
    }
    Ok(out)
}
