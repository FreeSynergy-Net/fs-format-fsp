//! Reading the `sets` of one kind: the generic word sets it offers, each with its version.
//!
//! Pattern: Interpreter - one array of tables walked once; a set is of the closed list, at version 1, and given once.

use crate::table::Section;
use crate::{Fault, FspError, MAX_ENTRIES, WordSet};

pub(crate) fn sets(section: &mut Section) -> Result<Vec<WordSet>, FspError> {
    let mut out = Vec::new();
    for mut entry in section.sections("sets", MAX_ENTRIES)? {
        let word = entry.text("set")?;
        let set = WordSet::from_word(&word).ok_or_else(|| entry.error(Fault::SetUnknown, "set"))?;
        if entry.number("version", 0, i64::MAX)? != Some(1) {
            return Err(entry.error(Fault::SetVersionUnknown, "version"));
        }
        if out.contains(&set) {
            return Err(entry.error(Fault::SetTwice, "set"));
        }
        entry.finish()?;
        out.push(set);
    }
    Ok(out)
}
