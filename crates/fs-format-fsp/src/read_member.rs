//! Reading the member keys of one `[[kinds]]` entry and checking them against the fields of the kind.
//!
//! Pattern: Interpreter - the keys are taken once; Specification - each named field has the type the role needs.
//!
//! The keys are `member-of`, `parent`, `name-role`, `order-role`, `format-role`, `compare-key`, `unique-in-parent` and `name-space`. A
//! kind with none of them is no member. Without `member-of`, `parent`, `unique-in-parent` and `name-space` have their own
//! faults; `name-role`, `order-role` and `compare-key` are `key-unknown`. A name-role field that is missing, or is not
//! required, or is not text or name, is `member-name-role-missing` or `member-name-role-type`.

use crate::read::{checked_optional, checked_texts};
use crate::table::Section;
use crate::{CompareKey, Fault, FieldType, FspError, KindSource, Member, names};

/// The member of `kind`, read from the keys of `section`; `None` when the sheet gives no `member-of`.
pub(crate) fn read(section: &mut Section, kind: &KindSource) -> Result<Option<Member>, FspError> {
    let of = checked_optional(section, "member-of", names::object_name)?;
    let parent = checked_optional(section, "parent", names::field_name)?;
    let name_role = checked_optional(section, "name-role", names::field_name)?;
    let order_role = checked_optional(section, "order-role", names::field_name)?;
    let format_role = checked_optional(section, "format-role", names::field_name)?;
    let compare = section.optional_text("compare-key")?;
    let given = section.has("unique-in-parent");
    let unique = checked_texts(
        section,
        "unique-in-parent",
        names::field_name,
        Fault::FieldNameTwice,
    )?;
    let name_space = checked_optional(section, "name-space", names::kebab)?;
    let Some(of) = of else {
        let refusal = [
            (parent.is_some(), "parent", Fault::ParentWithoutMemberOf),
            (
                given,
                "unique-in-parent",
                Fault::UniqueInParentWithoutMember,
            ),
            (
                name_space.is_some(),
                "name-space",
                Fault::NameSpaceWithoutMember,
            ),
            (name_role.is_some(), "name-role", Fault::KeyUnknown),
            (order_role.is_some(), "order-role", Fault::KeyUnknown),
            (format_role.is_some(), "format-role", Fault::KeyUnknown),
            (compare.is_some(), "compare-key", Fault::KeyUnknown),
        ];
        return match refusal.iter().find(|(present, _, _)| *present) {
            Some((_, key, fault)) => Err(section.error(*fault, key)),
            None => Ok(None),
        };
    };
    let Some(parent) = parent else {
        return Err(section.error(Fault::MemberOfWithoutParent, "member-of"));
    };
    check_parent(section, kind, &of, &parent)?;
    let Some(name_role) = name_role else {
        return Err(section.error(Fault::MemberNameRoleMissing, "name-role"));
    };
    check_name_role(section, kind, &name_role)?;
    if let Some(format) = &format_role {
        check_format_role(section, kind, format)?;
    }
    if let Some(order) = &order_role {
        let is_integer = field_type(kind, order) == Some(&FieldType::Int);
        if !is_integer {
            return Err(section.error(Fault::MemberOrderRoleType, "order-role"));
        }
    }
    let Some(word) = compare else {
        return Err(section.error(Fault::CompareKeyMissing, "compare-key"));
    };
    let compare_key = CompareKey::from_word(&word)
        .ok_or_else(|| section.error(Fault::CompareKeyUnknown, "compare-key"))?;
    if given && unique.is_empty() {
        return Err(section.error(Fault::UniqueInParentEmpty, "unique-in-parent"));
    }
    if unique.iter().any(|name| field_type(kind, name).is_none()) {
        return Err(section.error(Fault::UniqueInParentUnknown, "unique-in-parent"));
    }
    Ok(Some(Member {
        of,
        parent,
        name_role,
        order_role,
        format_role,
        compare_key,
        unique_in_parent: unique,
        name_space,
    }))
}

fn field_type<'a>(kind: &'a KindSource, name: &str) -> Option<&'a FieldType> {
    kind.fields
        .iter()
        .find(|f| f.name == name)
        .map(|f| &f.field_type)
}

fn check_parent(
    section: &Section,
    kind: &KindSource,
    of: &str,
    parent: &str,
) -> Result<(), FspError> {
    let field = kind.fields.iter().find(|f| f.name == parent);
    let Some(field) = field.filter(|f| f.field_type == FieldType::Ref) else {
        return Err(section.error(Fault::MemberParentNotReference, "parent"));
    };
    let target = kind.refs.iter().find(|(name, _)| name == parent);
    if target.is_none_or(|(_, target)| target != of) {
        return Err(section.error(Fault::MemberParentTargetDiffers, "parent"));
    }
    // A tree root is a parentless member of its own kind: only a kind that is a member of ITSELF may leave the parent optional.
    if !field.required && of != kind.kind {
        return Err(section.error(Fault::MemberParentNotRequired, "parent"));
    }
    if !kind.read_only.iter().any(|name| name == parent) {
        return Err(section.error(Fault::MemberParentNotReadOnly, "parent"));
    }
    Ok(())
}

fn check_name_role(section: &Section, kind: &KindSource, name: &str) -> Result<(), FspError> {
    let Some(field) = kind.fields.iter().find(|f| f.name == name) else {
        return Err(section.error(Fault::MemberNameRoleMissing, "name-role"));
    };
    let text = matches!(field.field_type, FieldType::Text | FieldType::Name);
    if !text || !field.required {
        return Err(section.error(Fault::MemberNameRoleType, "name-role"));
    }
    Ok(())
}

fn check_format_role(section: &Section, kind: &KindSource, name: &str) -> Result<(), FspError> {
    let Some(field) = kind.fields.iter().find(|f| f.name == name) else {
        return Err(section.error(Fault::MemberFormatRoleMissing, "format-role"));
    };
    let fits = matches!(
        field.field_type,
        FieldType::Text | FieldType::Name | FieldType::Enum(_)
    );
    if !fits || !field.required {
        return Err(section.error(Fault::MemberFormatRoleType, "format-role"));
    }
    Ok(())
}
