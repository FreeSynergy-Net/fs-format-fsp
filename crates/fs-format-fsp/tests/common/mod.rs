//! A small inline sheet to change one key at a time, and the refusal it gives.

#![allow(dead_code)]

use fs_format_fsp::{Fault, parse_module};

/// The root keys of a minimal sheet.
pub const ROOT: &str = "format = \"fsp/1\"\nrole = \"module\"\nmodule = \"probe\"\ncontract = \"probe\"\ncontract_version = \"0.1.0\"\nscope = \"own-contract\"\nform_source_level = 2\n";

/// A sheet with `root` lines after the root keys, one kind `notes` (object `Note`, title `title`) with `kind` lines and
/// the extra `fields` (inline tables), then `tail` (more tables).
#[must_use]
pub fn sheet(root: &str, kind: &str, fields: &[&str], tail: &str) -> String {
    let mut text = format!(
        "{ROOT}{root}\n[[kinds]]\nkind = \"notes\"\nobject = \"Note\"\nnames = \"title\"\n{kind}\nfield = [\n  {{ name = \"title\", basic = \"text\" }},\n"
    );
    for field in fields {
        text.push_str("  ");
        text.push_str(field);
        text.push_str(",\n");
    }
    text.push_str("]\n");
    text.push_str(tail);
    text
}

/// A sheet with one extra field.
#[must_use]
pub fn with_field(field: &str) -> String {
    sheet("", "", &[field], "")
}

/// A sheet with extra kind lines.
#[must_use]
pub fn with_kind(lines: &str) -> String {
    sheet("", lines, &[], "")
}

/// A command table with `extra` lines.
#[must_use]
pub fn command(extra: &str) -> String {
    format!(
        "\n[[commands]]\ncapability = \"note.create\"\nobject = \"Note\"\nactivity = \"Create\"\naccess = \"write\"\n{extra}\n"
    )
}

/// The fault and place of a refused text.
///
/// # Panics
/// When the text parses.
#[must_use]
pub fn refused(text: &str) -> (Fault, String) {
    let error = parse_module(text).expect_err(text);
    (error.fault(), error.place().to_owned())
}

/// A fault with its place.
#[must_use]
pub fn at(fault: Fault, place: &str) -> (Fault, String) {
    (fault, place.to_owned())
}

/// A sheet whose kind (title field `title`) has the extra kind `lines` and one `part` list of the given inline tables.
#[must_use]
pub fn with_parts(parts: &str) -> String {
    sheet("", "", &[], &format!("part = [\n{parts}\n]\n"))
}

/// The title field of a member kind: required text.
pub const TITLE: &str = "{ name = \"title\", basic = \"text\", required = true }";

/// The parent field of a member kind of `Folder`: required, read-only reference.
pub const PARENT: &str = "{ name = \"folder\", basic = \"reference\", target = \"Folder\", required = true, read_only = true }";

/// The order field of a member kind.
pub const RANK: &str = "{ name = \"rank\", basic = \"integer\" }";

/// Every member key of a kind that is a member of `Folder`.
pub const FULL: &str = "member-of = \"Folder\"\nparent = \"folder\"\nname-role = \"title\"\norder-role = \"rank\"\ncompare-key = \"case\"\nunique-in-parent = [\"title\"]\nname-space = \"entries\"\n";

/// One `[[kinds]]` entry (key, object name, title `title`) with extra `lines` and the given inline-table `fields`.
#[must_use]
pub fn kind_block(key: &str, object: &str, lines: &str, fields: &[&str]) -> String {
    format!(
        "\n[[kinds]]\nkind = \"{key}\"\nobject = \"{object}\"\nnames = \"title\"\n{lines}\nfield = [ {} ]\n",
        fields.join(", ")
    )
}

/// A sheet of one member kind `items` (object `Item`) with the given key `lines` and `fields`.
#[must_use]
pub fn member_sheet(lines: &str, fields: &[&str]) -> String {
    format!("{ROOT}{}", kind_block("items", "Item", lines, fields))
}

/// A sheet of the given `[[kinds]]` blocks.
#[must_use]
pub fn sheet_of(blocks: &[String]) -> String {
    format!("{ROOT}{}", blocks.concat())
}
