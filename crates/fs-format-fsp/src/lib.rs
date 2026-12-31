//! The FreeSynergy.Program format, `fsp/1`: ONE file type with TWO roles, read from TEXT into one checked value.
//! The header is `format = "fsp/1"` first and `role = "program" | "module"` second.
//!
//! 1. Role `program`: one program's name, version, title key, icon name, modules, frontends and the components the
//!    frontends are built from (ids and version floors only), read into a [`ProgramFile`]. A program file is data
//!    only and may come from a third party: a section that belongs to the module role (commands, kinds, rights,
//!    requirements, natives, sees, vault) is refused with `section-not-for-role`. Packaging, summary and catalog data
//!    are not in this file.
//! 2. Role `module`: one module's name, contract, requirements, commands, kinds and word policies, read into a
//!    [`ModuleSheet`]. A program-only section is refused the same way.
//!
//! [`parse`] reads either role; [`parse_program`] and [`parse_module`] ask for one (the role of the repository the file
//! is in) and refuse the other with `role-wrong`.
//!
//! The module role:
//!
//! The format reads no file: the composition root reads the sheet through the trusted path of the module host and hands
//! the text here (at most [`MAX_TEXT`] bytes). The module host takes [`ModuleSheet::commands`]; the object host takes
//! [`ModuleSheet::kinds`] as [`KindSource`] values and never a path.
//!
//! Field names of a sheet are written in camel case (`joinedAt`); the format turns every one of them into its kebab
//! form (`joined-at`) here, once, and refuses a kind in which two source names give one kebab name (`field-name-twice`).
//! Every key the grammar does not know is refused; every list is bounded; every refusal is a closed [`Fault`] with the
//! key path it happened at, shown only through the escaping display.
//!
//! What stays for the object host: whether a reference target outside the sheet is registered, whether the title field
//! is a text field, the host's own limits (modules, tables, name length), and the rules that need records (who may set
//! the flag of `Sees::Flag`, the evaluation of `Sees::Via` at read time, the AI ceiling at write, a reference only to a
//! readable target).
//!
//! Pattern: Interpreter - a TOML document walked once into one value; Value Object - the result is plain, checked data.

mod ai_access;
mod declared;
mod error;
mod fault;
mod fsp;
mod header;
mod history;
mod host_pattern;
mod kind;
mod member;
mod member_check;
mod model;
mod name_value;
mod names;
mod object_kind;
mod offers;
mod part;
mod part_check;
mod program_model;
mod program_names;
mod program_read;
mod read;
mod read_command;
mod read_field;
mod read_kind;
mod read_member;
mod read_part;
mod read_sees;
mod read_sets;
mod read_written;
mod sees;
mod service;
mod shadow;
mod store;
mod table;
mod through_check;
mod via;

pub use ai_access::AiAccess;
pub use declared::Declared;
pub use error::FspError;
pub use fault::Fault;
pub use fsp::{Fsp, parse, parse_module, parse_program, parse_program_command};
pub use header::Role;
pub use history::{FieldHistory, Finite, Renamed, Scalar};
pub use host_pattern::HostPattern;
pub use kind::{ComputedWord, FieldData, FieldType, GoneWord, KindSource, PartSource, WordSet};
pub use member::{CompareKey, Member};
pub use model::{
    Access, CommandSource, Help, ModuleSheet, ParamSource, ParamSourceForm, Policy, PolicyRule,
    Projection, ProjectionKind, Requirement, Rights, Scope,
};
pub use name_value::is_name_value;
pub use names::to_kebab;
pub use object_kind::ObjectKind;
pub use offers::{
    KindOffers, PART_READ_WORDS, PART_WRITE_WORDS, PartOffer, SET_WORDS, VALUE_KINDS, offers_of,
    value_kind,
};
pub use part::{ColumnNames, OneOf};
pub use program_model::{Component, Flow, Frontend, ModuleNeed, ProgramFile};
pub use program_names::{ComponentId, DescriptionPath, FlowName, IconName, TextKey};
pub use read_sees::SEES_MOST;
pub use sees::{Holder, Sees};
pub use service::ServiceSpec;
pub use store::{ServedBy, Store};

/// The registered format and its major, the first key of every fsp file.
pub const FORMAT_KEY: &str = "fsp/1";

/// The format name in refusal codes: `fsp-syntax`.
pub const FORMAT_NAME: &str = "fsp";

/// The longest fsp file, in bytes (the largest real module sheet is below 40 KiB).
pub const MAX_TEXT: usize = 128 * 1024;

/// The longest program file, in bytes.
pub const MAX_PROGRAM_TEXT: usize = 64 * 1024;

/// The most modules, the most frontends and the most components a program file names.
pub const MAX_PROGRAM_ENTRIES: usize = 16;

/// The most kinds of one sheet (the most tables a host builds for one module).
pub const MAX_KINDS: usize = 64;

/// The most fields of one kind, its parts counted (the most columns of one host table); also the most columns of one part.
pub const MAX_FIELDS: usize = 64;

/// The most commands of one sheet.
pub const MAX_COMMANDS: usize = 128;

/// The most params of one command.
pub const MAX_PARAMS: usize = 32;

/// The most entries of every other list (requirements, choices, sets, words, forms, projections).
pub const MAX_ENTRIES: usize = 64;

/// The longest text value of a key (a name, a text key, a version), in bytes.
pub const MAX_VALUE: usize = 256;

/// The most rows one record may hold in a part (`max` of a `multiple` field).
pub const MAX_PART_ROWS: u32 = 1024;

/// The kind version every kind of a sheet has today: the grammar has no version per kind yet.
pub const KIND_VERSION: u32 = 1;
