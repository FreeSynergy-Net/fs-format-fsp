//! The small checked values of a program file: text key, icon name, component id, description path.
//!
//! Pattern: Value Object - checked once at the edge, then read as written.

use std::fmt;

use fs_core_value::{CheckedName, ModuleName};

use crate::Fault;

macro_rules! kebab_value {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl $name {
            /// The value `text`, kept as written.
            ///
            /// # Errors
            /// [`Fault::NameInvalid`] when `text` is not a kebab word (the rule of the module name).
            pub fn parse(text: &str) -> Result<Self, Fault> {
                ModuleName::parse(text).map_err(|_| Fault::NameInvalid)?;
                Ok(Self(text.to_owned()))
            }

            /// The value as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

kebab_value!(
    /// The key of a text of the program's own texts (`tasks-title`); never a literal text.
    TextKey
);
kebab_value!(
    /// The name of a workflow (flow) a program ships (`new-contact`); a kebab word, unique in the program file.
    FlowName
);
kebab_value!(
    /// The id of a component a frontend is built from (`list-view`); a kebab word, checked here, looked up elsewhere.
    ComponentId
);
kebab_value!(
    /// The name of an icon of the icon set (`task-list`); never a file path.
    IconName
);

/// A path inside the package root: relative, no empty, `.` or `..` part (so no leading, trailing or doubled `/`), no backslash, no colon, no control character.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DescriptionPath(String);

impl DescriptionPath {
    /// The path `text`.
    ///
    /// # Errors
    /// [`Fault::PathInvalid`] for an empty path, an empty, `.` or `..` part (`/a`, `a/`, `a//b`, `a/./b`), a backslash, a colon or a control character (NUL, newline, tab, ...).
    pub fn parse(text: &str) -> Result<Self, Fault> {
        let bad = text.is_empty()
            || text.starts_with('/')
            || text.contains(['\\', ':'])
            || text.chars().any(char::is_control)
            || text.split('/').any(|part| matches!(part, "" | "." | ".."));
        if bad {
            return Err(Fault::PathInvalid);
        }
        Ok(Self(text.to_owned()))
    }

    /// The path as text, with `/` as separator.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DescriptionPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
