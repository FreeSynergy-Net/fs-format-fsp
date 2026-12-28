//! The checks of the member kinds against each other, once all kinds of the sheet are read.
//!
//! Pattern: Specification - a `member-of` chain between different kinds never closes into a cycle; kinds that share a
//! `name-space` agree on everything the host's one name table needs (container, compare key, unique fields, name type).
//!
//! A space word is scoped to ONE sheet by construction: a sheet reads only its own kinds, and the host qualifies the
//! space with the module name, so another module can never join this space by choosing the same word.

use std::collections::HashSet;

use crate::{Fault, FspError, KindSource, Member};

/// Check every member kind of `kinds`.
pub(crate) fn check(kinds: &[KindSource]) -> Result<(), FspError> {
    for (at, kind) in kinds.iter().enumerate() {
        if closes_a_cycle(kinds, kind) {
            let place = format!("kinds[{at}].member-of");
            return Err(FspError::new(Fault::MemberOfCycle, place));
        }
    }
    spaces(kinds)
}

/// Whether following `member-of` from `start` (a kind naming itself ends the walk) reaches `start` again.
fn closes_a_cycle(kinds: &[KindSource], start: &KindSource) -> bool {
    let mut current = start;
    for _ in 0..kinds.len() {
        let Some(member) = &current.member else {
            return false;
        };
        if member.of == current.kind {
            return false;
        }
        if member.of == start.kind {
            return true;
        }
        match kinds.iter().find(|k| k.kind == member.of) {
            Some(next) => current = next,
            None => return false,
        }
    }
    false
}

fn same_fields(left: &Member, right: &Member) -> bool {
    let left: HashSet<&String> = left.unique_in_parent.iter().collect();
    let right: HashSet<&String> = right.unique_in_parent.iter().collect();
    left == right
}

fn name_type<'a>(kind: &'a KindSource, member: &Member) -> Option<&'a crate::FieldType> {
    kind.fields
        .iter()
        .find(|f| f.name == member.name_role)
        .map(|f| &f.field_type)
}

fn spaces(kinds: &[KindSource]) -> Result<(), FspError> {
    for (at, kind) in kinds.iter().enumerate() {
        let Some(member) = &kind.member else { continue };
        let Some(space) = &member.name_space else {
            continue;
        };
        let first = kinds.iter().find(|k| {
            k.member
                .as_ref()
                .is_some_and(|m| m.name_space.as_ref() == Some(space))
        });
        let Some((first, other)) = first.and_then(|k| k.member.as_ref().map(|m| (k, m))) else {
            continue;
        };
        let fault = if other.of != member.of {
            Some(Fault::NameSpaceMemberOfDiffers)
        } else if other.compare_key != member.compare_key {
            Some(Fault::NameSpaceCompareKeyDiffers)
        } else if !same_fields(other, member) {
            Some(Fault::NameSpaceUniqueDiffers)
        } else if name_type(first, other) != name_type(kind, member) {
            Some(Fault::NameSpaceNameRoleDiffers)
        } else if other.format_role.is_some() != member.format_role.is_some() {
            Some(Fault::NameSpaceFormatRoleDiffers)
        } else {
            None
        };
        if let Some(fault) = fault {
            return Err(FspError::new(fault, format!("kinds[{at}].name-space")));
        }
    }
    Ok(())
}
