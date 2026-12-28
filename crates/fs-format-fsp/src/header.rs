//! The header of an fsp file: `format = "fsp/1"` first, then `role`; the role decides which sections the file may hold.
//!
//! One file type, two roles: a `program` file describes a program, a `module` file is a module's sheet. The role is
//! named in the file and checked against the role the caller asks for (the kind of the repository the file is in); a
//! section of the other role is refused with `section-not-for-role`, so a data-only program file, which may come from
//! a third party, can never give itself commands, kinds, rights or requirements through the shared schema.
//!
//! Pattern: Guard - the header is read and checked before any section is looked at.

use toml::Table;

use crate::table::Section;
use crate::{FORMAT_KEY, Fault, FspError, MAX_TEXT};

/// What an fsp file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The description of a program (a program repository).
    Program,
    /// The sheet of a module (a module repository).
    Module,
}

impl Role {
    /// The word of the role in the file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Program => "program",
            Self::Module => "module",
        }
    }

    /// The keys that only a file of the other role may have.
    const fn foreign(self) -> &'static [&'static str] {
        match self {
            Self::Program => &[
                "contract",
                "contract_version",
                "scope",
                "form_source_level",
                "provides",
                "host",
                "rights",
                "requires",
                "commands",
                "kinds",
                "projections",
                "natives",
                "sees",
                "vault",
            ],
            Self::Module => &["program", "frontend", "components"],
        }
    }
}

/// Read the text as TOML, check the header and the role of the file; the rest of the root is left in the section.
///
/// # Errors
/// [`Fault::TooLong`], [`Fault::NotToml`], [`Fault::FormatNotFirst`], [`Fault::FormatWrong`], [`Fault::KeyMissing`] or
/// [`Fault::WordUnknown`] for `role`, and [`Fault::RoleWrong`] when `asked` is given and the file says another role.
pub(crate) fn open(text: &str, asked: Option<Role>) -> Result<(Role, Section), FspError> {
    if text.len() > MAX_TEXT {
        return Err(FspError::new(Fault::TooLong, ""));
    }
    let table: Table = text
        .parse()
        .map_err(|_| FspError::new(Fault::NotToml, ""))?;
    if table.keys().next().map(String::as_str) != Some("format") {
        return Err(FspError::new(Fault::FormatNotFirst, "format"));
    }
    let mut root = Section::new(table, "");
    if root.text("format")? != FORMAT_KEY {
        return Err(FspError::new(Fault::FormatWrong, "format"));
    }
    let role = match root.text("role")?.as_str() {
        "program" => Role::Program,
        "module" => Role::Module,
        _ => return Err(root.error(Fault::WordUnknown, "role")),
    };
    if asked.is_some_and(|asked| asked != role) {
        return Err(root.error(Fault::RoleWrong, "role"));
    }
    root.refuse_any(role.foreign(), Fault::SectionNotForRole)?;
    Ok((role, root))
}
