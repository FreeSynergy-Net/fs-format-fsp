//! The check that a module's own command word is not a catalog synonym of another word.
//!
//! Pattern: Specification - the word of a capability (`note.createitem` has the word `createitem`) must not be a name
//! the synonym catalog maps to a different canonical word, because every reader of a target would read that name as the
//! canonical word and the module's own word would be shadowed. Canonical words (`create`, `update`) stay valid.

use std::sync::OnceLock;

use fs_format_synonyms::Synonyms;

use crate::{CommandSource, Fault, FspError};

/// The shipped catalog, read once; `None` only if the shipped file were refused (a test fails first).
fn catalog() -> Option<&'static Synonyms> {
    static CATALOG: OnceLock<Option<Synonyms>> = OnceLock::new();
    CATALOG.get_or_init(|| Synonyms::standard().ok()).as_ref()
}

/// Refuse the first command whose word is a catalog synonym of another word.
pub(crate) fn check(commands: &[CommandSource]) -> Result<(), FspError> {
    let Some(catalog) = catalog() else {
        return Ok(());
    };
    for (at, command) in commands.iter().enumerate() {
        let word = command.capability.rsplit('.').next().unwrap_or_default();
        if catalog.is_synonym_of_other(word) {
            let place = format!("commands[{at}].capability");
            return Err(FspError::new(Fault::SheetWordIsSynonym, place));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::catalog;

    #[test]
    fn the_shipped_catalog_loads() {
        assert!(catalog().is_some());
    }
}
