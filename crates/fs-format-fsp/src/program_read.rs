//! Reading the program role of an fsp file: the program, its modules, its frontends, its flows and its components.
//!
//! Pattern: Interpreter - the TOML tables are walked once; every check names its key path.

use std::collections::HashSet;

use fs_core_command::FrontendName;
use fs_core_value::{CheckedName, ModuleName, ProgramName};
use semver::{Version, VersionReq};

use crate::table::Section;
use crate::{
    Component, ComponentId, DescriptionPath, Fault, Flow, FlowName, Frontend, FspError, IconName,
    MAX_PROGRAM_ENTRIES, MAX_PROGRAM_TEXT, ModuleNeed, ProgramFile, TextKey,
};

fn named<T>(result: Result<T, Fault>, section: &Section, key: &str) -> Result<T, FspError> {
    result.map_err(|fault| section.error(fault, key))
}

fn text<T>(
    section: &mut Section,
    key: &str,
    parse: impl FnOnce(&str) -> Result<T, Fault>,
) -> Result<T, FspError> {
    let value = section.text(key)?;
    named(parse(&value), section, key)
}

/// Read the program file out of the root of a file whose header says `program`.
pub(crate) fn program_file(mut root: Section, length: usize) -> Result<ProgramFile, FspError> {
    if length > MAX_PROGRAM_TEXT {
        return Err(FspError::new(Fault::TooLong, ""));
    }
    let mut program = root.section("program")?;
    let name = text(&mut program, "name", |t| {
        ProgramName::parse(t).map_err(|_| Fault::NameInvalid)
    })?;
    let version = text(&mut program, "version", |t| {
        Version::parse(t).map_err(|_| Fault::VersionInvalid)
    })?;
    let title = text(&mut program, "title", TextKey::parse)?;
    let icon = text(&mut program, "icon", IconName::parse)?;
    program.finish()?;
    let modules = root
        .sections("module", MAX_PROGRAM_ENTRIES)?
        .into_iter()
        .map(module)
        .collect::<Result<Vec<_>, _>>()?;
    let frontends = root
        .sections("frontend", MAX_PROGRAM_ENTRIES)?
        .into_iter()
        .map(frontend)
        .collect::<Result<Vec<_>, _>>()?;
    let flows = root
        .sections("flow", MAX_PROGRAM_ENTRIES)?
        .into_iter()
        .map(flow)
        .collect::<Result<Vec<_>, _>>()?;
    let components = root
        .sections("components", MAX_PROGRAM_ENTRIES)?
        .into_iter()
        .map(component)
        .collect::<Result<Vec<_>, _>>()?;
    root.finish()?;
    check_once(modules.iter().map(|m| m.name.as_str()), "module")?;
    check_once(frontends.iter().map(|f| f.name.as_str()), "frontend")?;
    check_once(flows.iter().map(|f| f.name.as_str()), "flow")?;
    check_once(components.iter().map(|c| c.id.as_str()), "components")?;
    check_start(&frontends)?;
    Ok(ProgramFile {
        name,
        version,
        title,
        icon,
        modules,
        frontends,
        flows,
        components,
    })
}

fn module(mut section: Section) -> Result<ModuleNeed, FspError> {
    let name = text(&mut section, "name", |t| {
        ModuleName::parse(t).map_err(|_| Fault::NameInvalid)
    })?;
    let requires = text(&mut section, "requires", |t| {
        VersionReq::parse(t).map_err(|_| Fault::VersionInvalid)
    })?;
    section.finish()?;
    Ok(ModuleNeed { name, requires })
}

fn frontend(mut section: Section) -> Result<Frontend, FspError> {
    let name = text(&mut section, "name", |t| {
        FrontendName::parse(t).map_err(|_| Fault::NameInvalid)
    })?;
    let description = text(&mut section, "description", DescriptionPath::parse)?;
    let start = section.flag("start")?;
    section.finish()?;
    Ok(Frontend {
        name,
        description,
        start,
    })
}

fn flow(mut section: Section) -> Result<Flow, FspError> {
    let name = text(&mut section, "name", FlowName::parse)?;
    let description = text(&mut section, "description", DescriptionPath::parse)?;
    if !description.as_str().starts_with("flows/") || description.as_str().ends_with('/') {
        return Err(section.error(Fault::FlowPathOutside, "description"));
    }
    section.finish()?;
    Ok(Flow { name, description })
}

fn component(mut section: Section) -> Result<Component, FspError> {
    let id = text(&mut section, "id", ComponentId::parse)?;
    let min_version = text(&mut section, "min_version", |t| {
        Version::parse(t).map_err(|_| Fault::VersionInvalid)
    })?;
    section.finish()?;
    Ok(Component { id, min_version })
}

fn check_once<'a>(names: impl Iterator<Item = &'a str>, place: &str) -> Result<(), FspError> {
    let mut seen = HashSet::new();
    if names.into_iter().any(|name| !seen.insert(name)) {
        return Err(FspError::new(Fault::NameTwice, place));
    }
    Ok(())
}

fn check_start(frontends: &[Frontend]) -> Result<(), FspError> {
    match frontends.iter().filter(|f| f.start).count() {
        0 => Err(FspError::new(Fault::NoStartFrontend, "frontend")),
        1 => Ok(()),
        _ => Err(FspError::new(Fault::SeveralStartFrontends, "frontend")),
    }
}
