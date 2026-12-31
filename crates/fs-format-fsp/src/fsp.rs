//! The entry points: read an fsp file of either role, or of the role the caller asks for.
//!
//! Pattern: Facade - one header reader, then the reader of the role.

use fs_core_command::Command;

use crate::header::{Role, open};
use crate::program_read::program_file;
use crate::read::module_sheet;
use crate::{FspError, ModuleSheet, ProgramFile};

/// An fsp file read and checked: a program description or a module sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fsp {
    /// A program file.
    Program(ProgramFile),
    /// A module sheet.
    Module(ModuleSheet),
}

/// Read `text` as an fsp file of the role it names.
///
/// # Errors
/// An [`FspError`] naming the fault and the key path.
pub fn parse(text: &str) -> Result<Fsp, FspError> {
    let (role, root) = open(text, None)?;
    match role {
        Role::Program => program_file(root, text.len()).map(Fsp::Program),
        Role::Module => module_sheet(root).map(Fsp::Module),
    }
}

/// Read `text` as a program file; a module file is refused with `role-wrong`.
///
/// # Errors
/// An [`FspError`] naming the fault and the key path.
pub fn parse_program(text: &str) -> Result<ProgramFile, FspError> {
    let (_, root) = open(text, Some(Role::Program))?;
    program_file(root, text.len())
}

/// Read `text` as a module sheet; a program file is refused with `role-wrong`.
///
/// # Errors
/// An [`FspError`] naming the fault and the key path.
pub fn parse_module(text: &str) -> Result<ModuleSheet, FspError> {
    let (_, root) = open(text, Some(Role::Module))?;
    module_sheet(root)
}

/// The command of the program file text: `Render` of the program, no frontend (the opener resolves the start one).
///
/// # Errors
/// As [`parse_program`].
pub fn parse_program_command(text: &str) -> Result<Command, FspError> {
    parse_program(text).map(|file| file.command())
}
