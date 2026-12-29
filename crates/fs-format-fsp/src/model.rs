//! The module sheet as a value: the module, its contract, its requirements, its commands for the module host, its kinds
//! for the object host, its word policies and its projections.
//!
//! Pattern: Value Object - plain checked data, in the order of the sheet.

use fs_core_value::ModuleName;
use semver::{Version, VersionReq};

use crate::KindSource;

/// Where the module's contract comes from (closed: `own-contract`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// The module defines its own contract.
    OwnContract,
}

/// The rights rule of the whole sheet (closed: `owner-only`, also when the sheet says nothing).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rights {
    /// A record belongs to its owner alone until a `sees` rule says more.
    OwnerOnly,
}

/// A module this one needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    /// The module.
    pub module: ModuleName,
    /// Whether the module cannot start without it.
    pub required: bool,
    /// The lowest version of it that works.
    pub at_least: Version,
}

/// The access a command asks for (closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Access {
    /// Reads only.
    Read,
    /// Writes.
    Write,
    /// Deletes.
    Delete,
}

/// The help of a command: the topic and the text key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Help {
    /// The help topic (kebab).
    pub topic: String,
    /// The text key of the help text.
    pub text: String,
}

/// The form a param takes its choices from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSourceForm {
    /// The form with its version (`ai-choices@1.0.0`).
    pub form: String,
    /// The part of the form (kebab).
    pub scope: String,
}

/// One fixed choice of a param: the text key of its label and the value it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamChoice {
    /// The text key of the label shown.
    pub label: String,
    /// The value sent (a kebab word).
    pub value: String,
}

/// One param of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSource {
    /// The param path as written (`inReplyTo`): the module host's wire name, not converted.
    pub path: String,
    /// The param type, a word of the module host's vocabulary (`reference`, `multilineText`).
    pub param_type: String,
    /// Whether it must be given.
    pub required: bool,
    /// Its place in the form.
    pub order: Option<u32>,
    /// The text key of its label.
    pub label: Option<String>,
    /// The text key of its hint.
    pub hint: Option<String>,
    /// The kind field it fills (kebab).
    pub field: Option<String>,
    /// The text key of its group.
    pub group: Option<String>,
    /// The smallest number it takes.
    pub min: Option<i64>,
    /// The form it takes its choices from.
    pub source: Option<ParamSourceForm>,
    /// The fixed choices of the param (a select), in the order written; empty when it has none.
    pub choices: Vec<ParamChoice>,
}

/// One command of the module, for the module host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSource {
    /// The capability (`conversation.add-participant`).
    pub capability: String,
    /// The object kind it acts on.
    pub object: String,
    /// The activity word (`Create`).
    pub activity: String,
    /// The access it asks for.
    pub access: Access,
    /// The call of the module host (`FormSource.invoke`).
    pub call: Option<String>,
    /// A person must act.
    pub human_only: bool,
    /// Only the seat itself may act.
    pub seat_only: bool,
    /// The revision the person saw must come with it (`expect = "required"`).
    pub expect_revision: bool,
    /// The text key of the question asked first.
    pub question: Option<String>,
    /// The generic read it is (`get`, `list`, `search`).
    pub reads: Option<String>,
    /// The text key of its label.
    pub label: Option<String>,
    /// Its help.
    pub help: Option<Help>,
    /// Its params, in sheet order.
    pub params: Vec<ParamSource>,
}

/// What a kind's policy says about one generic word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyRule {
    /// The word exists, with tighter rules.
    Word {
        /// The word (kebab).
        word: String,
        /// A person must act.
        human_only: bool,
        /// The revision the person saw must come with it.
        expect_revision: bool,
        /// The text key of the question asked first.
        ask: Option<String>,
    },
    /// The word does not exist for the kind.
    Absent {
        /// The word (kebab).
        word: String,
        /// The text key of the reason.
        reason: String,
    },
}

/// A policy of one kind (by its sheet key).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// The sheet key of the kind.
    pub kind: String,
    /// The rule.
    pub rule: PolicyRule,
}

/// The fields of one kind a projection lets out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionKind {
    /// The sheet key of the kind.
    pub kind: String,
    /// The fields (kebab).
    pub fields: Vec<String>,
}

/// A narrow reading other modules get (`[projections.names]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    /// The projection name (kebab).
    pub name: String,
    /// The capabilities that serve it.
    pub words: Vec<String>,
    /// The kinds and the fields it lets out.
    pub kinds: Vec<ProjectionKind>,
}

/// One module sheet, read and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleSheet {
    /// The module.
    pub module: ModuleName,
    /// The contract it implements (kebab).
    pub contract: String,
    /// The version of the contract.
    pub contract_version: Version,
    /// Where the contract comes from.
    pub scope: Scope,
    /// The level of the form source.
    pub form_source_level: u8,
    /// The kind keys it provides.
    pub provides: Vec<String>,
    /// The host versions that serve it.
    pub host: Option<VersionReq>,
    /// The rights rule.
    pub rights: Rights,
    /// The modules it needs, in sheet order (the composition root registers modules in this order).
    pub requires: Vec<Requirement>,
    /// The commands, for the module host.
    pub commands: Vec<CommandSource>,
    /// The kinds, for the object host.
    pub kinds: Vec<KindSource>,
    /// The word policies of its kinds.
    pub policies: Vec<Policy>,
    /// Its projections.
    pub projections: Vec<Projection>,
}
