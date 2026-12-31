//! Reading `word_written` of a kind: the read-only columns the module's own word may write.
//!
//! Pattern: Guard - the list is checked against the columns the kind already declared read-only; nothing is added.
//!
//! A name is a read-only plain field of the kind (`sequence`) or a read-only column of one of its parts, written
//! `<part>-*-<column>`. A name that is neither is refused (`word-written-invalid`), a name given twice too
//! (`word-written-twice`). The host keeps refusing these columns on every generic word.

use crate::read::checked_texts;
use crate::table::Section;
use crate::{Fault, FspError, KindSource};

pub(crate) fn read(section: &mut Section, kind: &KindSource) -> Result<Vec<String>, FspError> {
    let place = section.place("word_written");
    let words = checked_texts(section, "word_written", shape, Fault::WordWrittenTwice)?;
    for word in &words {
        if !is_read_only(kind, word) {
            return Err(FspError::new(Fault::WordWrittenInvalid, place));
        }
    }
    Ok(words)
}

fn is_read_only(kind: &KindSource, word: &str) -> bool {
    if kind.read_only.iter().any(|name| name == word) {
        return true;
    }
    let Some((part, column)) = word.split_once("-*-") else {
        return false;
    };
    kind.parts
        .iter()
        .any(|p| p.name == part && p.read_only.iter().any(|name| name == column))
}

/// The shape of a name: lower-case letters, digits, `-` and the `*` of a part column; the real check is the lookup.
fn shape(text: &str) -> Result<String, Fault> {
    let fine = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '*');
    if fine {
        Ok(text.to_owned())
    } else {
        Err(Fault::NameInvalid)
    }
}
