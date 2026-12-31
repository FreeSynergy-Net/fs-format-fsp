//! The forms of the names of a sheet, and the one turn of a camel-case field name into its kebab form.
//!
//! Pattern: Specification - each function says what one kind of name looks like; the field name rule is the kebab word of
//! `fs-core-value`, so the host never converts again.

use fs_core_value::check_kebab;
use semver::Version;

use crate::Fault;

/// The longest text key (`message.membership.joined-at`), in bytes.
const TEXT_KEY_MAX: usize = 128;

/// The longest word of the module host's vocabulary (an activity, a param type, a call part), in bytes.
const WORD_MAX: usize = 32;

/// The kebab form of a source field name: every ASCII capital becomes `-` and its lower case, every `_` becomes `-`;
/// nothing else changes (`joinedAt` and `joined_at` both give `joined-at`). The result is not checked here.
#[must_use]
pub fn to_kebab(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + 4);
    for c in source.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else if c == '_' {
            out.push('-');
        } else {
            out.push(c);
        }
    }
    out
}

/// A field name in its kebab form; a source name that does not give a kebab word (a leading capital, `--`, a non-ASCII
/// letter) is refused.
pub(crate) fn field_name(source: &str) -> Result<String, Fault> {
    let kebab = to_kebab(source);
    check_kebab(&kebab).map_err(|_| Fault::NameInvalid)?;
    Ok(kebab)
}

/// A kebab word kept as written (a kind key, a module, a word, a topic).
pub(crate) fn kebab(text: &str) -> Result<String, Fault> {
    check_kebab(text).map_err(|_| Fault::NameInvalid)?;
    Ok(text.to_owned())
}

/// The name of an object kind (`Conversation`): a capital, then ASCII letters and digits, at most 64 bytes.
pub(crate) fn object_name(text: &str) -> Result<String, Fault> {
    let formed = text.len() <= 64
        && text.starts_with(|c: char| c.is_ascii_uppercase())
        && text.chars().all(|c| c.is_ascii_alphanumeric());
    if formed {
        Ok(text.to_owned())
    } else {
        Err(Fault::NameInvalid)
    }
}

/// Parts joined by `.`, none empty, each checked by `part`; at most `max` bytes.
fn dotted(text: &str, max: usize, part: impl Fn(&str) -> bool) -> Result<String, Fault> {
    if text.len() <= max && text.split('.').all(|p| !p.is_empty() && part(p)) {
        Ok(text.to_owned())
    } else {
        Err(Fault::NameInvalid)
    }
}

/// The key of a text of the module's texts (`message.param.shareHistory`): parts of ASCII letters, digits, `-` and `_`,
/// each starting with a letter, joined by `.`; never a literal text.
pub(crate) fn text_key(text: &str) -> Result<String, Fault> {
    dotted(text, TEXT_KEY_MAX, |p| {
        p.starts_with(|c: char| c.is_ascii_alphabetic())
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

/// A capability (`conversation.add-participant`): kebab words joined by `.`.
pub(crate) fn capability(text: &str) -> Result<String, Fault> {
    dotted(text, TEXT_KEY_MAX, |p| check_kebab(p).is_ok())
}

/// A call of the module host (`FormSource.invoke`): ASCII-letter words joined by `.`.
pub(crate) fn call(text: &str) -> Result<String, Fault> {
    dotted(text, TEXT_KEY_MAX, |p| {
        p.chars().all(|c| c.is_ascii_alphabetic())
    })
}

/// A word of the module host's open vocabulary (`Create`, `multilineText`): 1 to 32 ASCII letters.
pub(crate) fn letters(text: &str) -> Result<String, Fault> {
    let formed =
        !text.is_empty() && text.len() <= WORD_MAX && text.chars().all(|c| c.is_ascii_alphabetic());
    if formed {
        Ok(text.to_owned())
    } else {
        Err(Fault::NameInvalid)
    }
}

/// A word of a choice (`transport-only`): ASCII letters, digits, `-` and `_`, at most 63 bytes (it goes into a check
/// of the host's table, so no quote and no space).
pub(crate) fn choice(text: &str) -> Result<String, Fault> {
    let formed = !text.is_empty()
        && text.len() <= 63
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if formed {
        Ok(text.to_owned())
    } else {
        Err(Fault::NameInvalid)
    }
}

/// A form with its version (`documents@1.0.0`): a kebab word, `@`, a semantic version.
pub(crate) fn form_reference(text: &str) -> Result<String, Fault> {
    let (name, version) = text.split_once('@').ok_or(Fault::NameInvalid)?;
    check_kebab(name).map_err(|_| Fault::NameInvalid)?;
    Version::parse(version).map_err(|_| Fault::VersionInvalid)?;
    Ok(text.to_owned())
}
