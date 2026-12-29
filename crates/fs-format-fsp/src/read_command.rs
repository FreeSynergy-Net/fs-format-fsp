//! Reading one `[[commands]]` entry with its params, for the module host.
//!
//! Pattern: Interpreter - one table walked once; every key is taken or refused as unknown.

use toml::Value;

use crate::read::{at, checked_optional, checked_text};
use crate::table::Section;
use crate::{
    Access, CommandSource, Fault, FspError, Help, MAX_CHOICES, MAX_PARAMS, ParamChoice,
    ParamSource, ParamSourceForm, names,
};

/// `expect = "required"` is the one word of `expect`; missing is `false`.
pub(crate) fn expect_revision(section: &mut Section) -> Result<bool, FspError> {
    match section.optional_text("expect")?.as_deref() {
        None => Ok(false),
        Some("required") => Ok(true),
        Some(_) => Err(section.error(Fault::WordUnknown, "expect")),
    }
}

/// A param path as written: an ASCII letter, then ASCII letters and digits, at most 63 bytes.
fn path(text: &str) -> Result<String, Fault> {
    let formed = text.len() <= 63
        && text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text.chars().all(|c| c.is_ascii_alphanumeric());
    if formed {
        Ok(text.to_owned())
    } else {
        Err(Fault::NameInvalid)
    }
}

pub(crate) fn command(mut section: Section) -> Result<CommandSource, FspError> {
    let capability = checked_text(&mut section, "capability", names::capability)?;
    let object = checked_text(&mut section, "object", names::object_name)?;
    let activity = checked_text(&mut section, "activity", names::letters)?;
    let access = match section.text("access")?.as_str() {
        "read" => Access::Read,
        "write" => Access::Write,
        "delete" => Access::Delete,
        _ => return Err(section.error(Fault::WordUnknown, "access")),
    };
    let call = checked_optional(&mut section, "call", names::call)?;
    let human_only = section.flag("human_only")?;
    let seat_only = section.flag("seat_only")?;
    let expect_revision = expect_revision(&mut section)?;
    let question = checked_optional(&mut section, "question", names::text_key)?;
    let reads = checked_optional(&mut section, "reads", names::kebab)?;
    let label = checked_optional(&mut section, "label", names::text_key)?;
    let help = if section.has("help") {
        let mut help = section.section("help")?;
        let topic = checked_text(&mut help, "topic", names::kebab)?;
        let text = checked_text(&mut help, "text", names::text_key)?;
        help.finish()?;
        Some(Help { topic, text })
    } else {
        None
    };
    let params = section
        .sections("params", MAX_PARAMS)?
        .into_iter()
        .map(param)
        .collect::<Result<Vec<_>, _>>()?;
    section.finish()?;
    Ok(CommandSource {
        capability,
        object,
        activity,
        access,
        call,
        human_only,
        seat_only,
        expect_revision,
        question,
        reads,
        label,
        help,
        params,
    })
}

fn param(mut section: Section) -> Result<ParamSource, FspError> {
    let path = checked_text(&mut section, "path", path)?;
    let param_type = checked_text(&mut section, "type", names::letters)?;
    let required = section.flag("required")?;
    let order = section
        .number("order", 0, i64::from(u16::MAX))?
        .and_then(|n| u32::try_from(n).ok());
    let label = checked_optional(&mut section, "label", names::text_key)?;
    let hint = checked_optional(&mut section, "hint", names::text_key)?;
    let field = checked_optional(&mut section, "field", names::field_name)?;
    let group = checked_optional(&mut section, "group", names::text_key)?;
    let min = section.number("min", i64::from(i32::MIN), i64::from(i32::MAX))?;
    let source = match section.optional("source") {
        None => None,
        Some(Value::Table(table)) => {
            let mut source = Section::new(table, section.place("source"));
            let text = source.text("form")?;
            let form = at(names::form_reference(&text), source.place("form"))?;
            let scope = checked_text(&mut source, "scope", names::kebab)?;
            source.finish()?;
            Some(ParamSourceForm { form, scope })
        }
        Some(_) => return Err(section.error(Fault::TypeWrong, "source")),
    };
    let choices = section
        .sections("choices", MAX_CHOICES)?
        .into_iter()
        .map(|mut choice| {
            let label = checked_text(&mut choice, "label", names::text_key)?;
            let value = checked_text(&mut choice, "value", names::kebab)?;
            choice.finish()?;
            Ok(ParamChoice { label, value })
        })
        .collect::<Result<Vec<_>, FspError>>()?;
    // A select whose values or labels repeat would send an answer the person did not pick.
    for (at, choice) in choices.iter().enumerate() {
        if choices[..at]
            .iter()
            .any(|seen| seen.value == choice.value || seen.label == choice.label)
        {
            return Err(section.error(Fault::ChoiceTwice, &format!("choices[{at}]")));
        }
    }
    section.finish()?;
    Ok(ParamSource {
        path,
        param_type,
        required,
        order,
        label,
        hint,
        field,
        group,
        min,
        source,
        choices,
    })
}
