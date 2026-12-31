//! The program file as a value, and the command it gives.
//!
//! Pattern: Value Object - plain checked data; `command` builds the one command of the command crate from it.

use fs_core_command::{Command, FrontendName, Mode, Target};
use fs_core_value::{ModuleName, ProgramName};
use semver::{Version, VersionReq};

use crate::{ComponentId, DescriptionPath, Fault, FlowName, FspError, IconName, TextKey};

/// A module the program needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleNeed {
    /// The module.
    pub name: ModuleName,
    /// The versions of it the program works with.
    pub requires: VersionReq,
}

/// A frontend the program can open in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frontend {
    /// The frontend.
    pub name: FrontendName,
    /// The description of its forms, a path inside the package.
    pub description: DescriptionPath,
    /// Whether it is the one the program opens in without a choice.
    pub start: bool,
}

/// A workflow the program ships: its name and the description file below `flows/`. A workflow several programs use belongs to its module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    /// The flow, unique in the program file.
    pub name: FlowName,
    /// The description file, a path inside the package that starts with `flows/` (no `..`, no absolute path, no link).
    pub description: DescriptionPath,
}

/// A component a frontend is built from: its id and the lowest version it works with. Ids and floors only: the chosen
/// versions and digests are resolver output, never written here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// The component.
    pub id: ComponentId,
    /// The lowest version of it the frontend works with; a typed semantic version, a pre-release (`1.0.0-rc.1`) is allowed
    /// (the resolver decides what satisfies it).
    pub min_version: Version,
}

/// One program file, read and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramFile {
    pub(crate) name: ProgramName,
    pub(crate) version: Version,
    pub(crate) title: TextKey,
    pub(crate) icon: IconName,
    pub(crate) modules: Vec<ModuleNeed>,
    pub(crate) frontends: Vec<Frontend>,
    pub(crate) flows: Vec<Flow>,
    pub(crate) components: Vec<Component>,
}

impl ProgramFile {
    /// The program.
    #[must_use]
    pub const fn name(&self) -> &ProgramName {
        &self.name
    }

    /// The version of the package.
    #[must_use]
    pub const fn version(&self) -> &Version {
        &self.version
    }

    /// The key of the program's title text.
    #[must_use]
    pub const fn title(&self) -> &TextKey {
        &self.title
    }

    /// The name of the program's icon.
    #[must_use]
    pub const fn icon(&self) -> &IconName {
        &self.icon
    }

    /// The modules the program needs, in file order.
    #[must_use]
    pub fn modules(&self) -> &[ModuleNeed] {
        &self.modules
    }

    /// The frontends, in file order.
    #[must_use]
    pub fn frontends(&self) -> &[Frontend] {
        &self.frontends
    }

    /// The workflows the program ships, in file order.
    #[must_use]
    pub fn flows(&self) -> &[Flow] {
        &self.flows
    }

    /// Every flow description file must be in the package: `exists` answers for one path inside the package (the installer's own view; the
    /// format does no file access).
    ///
    /// # Errors
    /// [`Fault::FlowMissing`] at `flow[n].description` for the first named file that is not there.
    pub fn check_flow_files(&self, exists: impl Fn(&str) -> bool) -> Result<(), FspError> {
        for (at, flow) in self.flows.iter().enumerate() {
            if !exists(flow.description.as_str()) {
                return Err(FspError::new(
                    Fault::FlowMissing,
                    format!("flow[{at}].description"),
                ));
            }
        }
        Ok(())
    }

    /// The components the frontends are built from, in file order.
    #[must_use]
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// The frontend with `start = true`; the reader guarantees there is exactly one.
    #[must_use]
    pub fn start_frontend(&self) -> Option<&Frontend> {
        self.frontends.iter().find(|frontend| frontend.start)
    }

    /// The command "render this program": `Render`, the program, no frontend, no params. The part that opens the
    /// window resolves the start frontend ([`start_frontend`](Self::start_frontend)).
    ///
    /// # Panics
    /// Never: a program command has no params, so no bound is breached.
    #[must_use]
    pub fn command(&self) -> Command {
        let target = Target::Program {
            name: self.name.clone(),
            frontend: None,
        };
        Command::new(Mode::Render, target, Vec::new()).expect("a program command holds every bound")
    }
}
