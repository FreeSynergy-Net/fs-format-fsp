//! The check of a flag sight that reaches a neighbour only through a projection (`only_through`).
//!
//! Pattern: Specification - after the kinds and the projections are read, each such sight names a projection of the sheet that lists the kind and lets out plain fields only.

use crate::{Fault, FspError, KindSource, Projection, Sees};

/// Every `Sees::FlagThrough` names a projection that exists, lists its kind, and holds only plain fields of the kind (no part, no `computed` column: the
/// projection is what a stranger sees, so it never holds what the host fills or what is owned in parts).
pub(crate) fn check(kinds: &[KindSource], projections: &[Projection]) -> Result<(), FspError> {
    for (at, kind) in kinds.iter().enumerate() {
        for (entry, sees) in kind.sees.iter().enumerate() {
            check_entry(kind, at, entry, sees, projections)?;
        }
    }
    Ok(())
}

fn check_entry(
    kind: &KindSource,
    at: usize,
    entry: usize,
    sees: &Sees,
    projections: &[Projection],
) -> Result<(), FspError> {
    {
        let Sees::FlagThrough { projection, .. } = sees else {
            return Ok(());
        };
        let place = format!("kinds[{at}].sees[{entry}]");
        let listed = projections
            .iter()
            .find(|p| p.name == *projection)
            .and_then(|p| p.kinds.iter().find(|k| k.kind == kind.key));
        let Some(listed) = listed else {
            return Err(FspError::new(Fault::FlagThroughProjection, place));
        };
        let plain = |field: &String| {
            kind.fields.iter().any(|f| f.name == *field)
                && !kind.computed.iter().any(|(name, _)| name == field)
        };
        if !listed.fields.iter().all(plain) {
            return Err(FspError::new(Fault::FlagThroughProjection, place));
        }
    }
    Ok(())
}
