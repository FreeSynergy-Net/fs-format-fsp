//! The kind key `group`: a module sheet makes a kind OWN a group kind as data (the participants of a conversation are a host group).
//!
//! Pattern: Value Object + Interpreter - `group = { origin = "<field>", external = "<field>", max_depth = <1..64> }`. `origin` and `external`
//! NAME EXISTING fields of the kind (the host writes them, the reader only checks the names and the types): `origin` is a choice with exactly the
//! values `own` and `mirrored`, `external` an optional text. `max_depth` is 1 to 64; a value outside is refused, never clamped. A group kind is no
//! member kind and has no `follows`; it may extend other kinds (the groups are actors: `Object`, `Standard`, `HumanOnly`). The group space of the host
//! is the kind's own name until a sheet needs another one.

use crate::table::Section;
use crate::{Fault, FieldType, FspError, KindSource};

/// The deepest nesting a sheet may ask for.
pub const MAX_GROUP_DEPTH: u8 = 64;

/// The group a kind owns: the data of the host's group spec, mapped 1:1 in the one place that turns a sheet into a kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSpec {
    /// The choice field (`own`, `mirrored`) that says where the group came from (host-written).
    pub origin: String,
    /// The optional text field that holds the name of the outside group a mirrored group stands for (host-written).
    pub external: Option<String>,
    /// How deep groups may nest (1 to 64).
    pub max_depth: u8,
}

fn field<'a>(kind: &'a KindSource, name: &str) -> Option<&'a FieldType> {
    kind.fields
        .iter()
        .find(|f| f.name == name)
        .map(|f| &f.field_type)
}

/// Reads the key `group` of a kind section (after the fields, `member` and `follows` are known); `None` when the key is absent.
pub(crate) fn read(
    section: &mut Section,
    kind: &KindSource,
) -> Result<Option<GroupSpec>, FspError> {
    if !section.has("group") {
        return Ok(None);
    }
    let mut table = section.section("group")?;
    let origin = table.text("origin")?;
    let external = table.optional_text("external")?;
    let depth = table.number("max_depth", i64::MIN, i64::MAX)?;
    let max_depth = depth
        .and_then(|n| u8::try_from(n).ok())
        .filter(|n| (1..=MAX_GROUP_DEPTH).contains(n))
        .ok_or_else(|| table.error(Fault::GroupDepthOutOfRange, "max_depth"))?;
    match field(kind, &origin) {
        None => return Err(table.error(Fault::GroupFieldUnknown, "origin")),
        Some(FieldType::Enum(values))
            if values.len() == 2
                && values.iter().any(|v| v == "own")
                && values.iter().any(|v| v == "mirrored") => {}
        Some(_) => return Err(table.error(Fault::GroupOriginWrong, "origin")),
    }
    if let Some(name) = &external {
        match field(kind, name) {
            None => return Err(table.error(Fault::GroupFieldUnknown, "external")),
            Some(FieldType::Text) => {}
            Some(_) => return Err(table.error(Fault::GroupExternalNotText, "external")),
        }
    }
    table.finish()?;
    if kind.member.is_some() {
        return Err(section.error(Fault::GroupWithMember, "group"));
    }
    if kind.follows.is_some() {
        return Err(section.error(Fault::GroupWithFollows, "group"));
    }
    Ok(Some(GroupSpec {
        origin,
        external,
        max_depth,
    }))
}
