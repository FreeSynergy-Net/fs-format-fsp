//! The column history of a field: the version it joined, its default, a rename, its retirement.
//!
//! Pattern: Value Object (plain checked data; the object host derives the migration steps from it in version order and
//! writes the SQL itself from checked words only) + Interpreter (the keys are read once into one value).
//!
//! A sheet never carries SQL: it carries versions. `since` is the kind version a field joined in (default 1). A field that
//! was renamed says `was` (the previous kebab name) and `renamed_in` (the version of the rename). A field that is dropped
//! says `retired_in`. A `required` field that joined after version 1 carries a `default` (a scalar) for the rows that exist.

use crate::table::Section;
use crate::{Fault, FieldData, FspError, names};

/// A finite floating-point number kept as its bits, so that the value is `Eq` and `Hash`-free of surprises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finite(u64);

impl Finite {
    /// The number, or `None` when it is not finite.
    #[must_use]
    pub fn new(number: f64) -> Option<Self> {
        number.is_finite().then(|| Self(number.to_bits()))
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> f64 {
        f64::from_bits(self.0)
    }
}

/// The default of a column that joined late: a scalar of the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scalar {
    /// A whole number.
    Int(i64),
    /// A finite number.
    Real(Finite),
    /// `true` or `false`.
    Bool(bool),
    /// A text (the host judges it against the column type).
    Text(String),
}

/// A rename: the previous name and the kind version it changed in. A field has ONE rename (a second rename is a new field
/// that retires the old one and carries `was` itself).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renamed {
    /// The previous kebab name (`was`).
    pub was: String,
    /// The kind version of the rename (`renamed_in`).
    pub in_version: u32,
}

/// The history of one field or part column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldHistory {
    /// The kind version the field joined in (`since`, at least 1).
    pub since: u32,
    /// The value existing rows get when a required field joins after version 1 (`default`).
    pub default: Option<Scalar>,
    /// The rename, if the field has one.
    pub renamed: Option<Renamed>,
    /// The kind version the field was retired in (`retired_in`); the column is dropped then.
    pub retired_in: Option<u32>,
}

impl Default for FieldHistory {
    fn default() -> Self {
        Self {
            since: 1,
            default: None,
            renamed: None,
            retired_in: None,
        }
    }
}

fn version(section: &mut Section, key: &str) -> Result<Option<u32>, FspError> {
    Ok(section
        .number(key, 1, i64::from(u32::MAX))?
        .and_then(|n| u32::try_from(n).ok()))
}

/// Reads the history keys of one field or part column. `required` is the field's own flag.
pub(crate) fn read(section: &mut Section, required: bool) -> Result<FieldHistory, FspError> {
    let since = version(section, "since")?.unwrap_or(1);
    let default = match section.optional("default") {
        None => None,
        Some(toml::Value::Integer(n)) => Some(Scalar::Int(n)),
        Some(toml::Value::Float(x)) => {
            Some(Scalar::Real(Finite::new(x).ok_or_else(|| {
                section.error(Fault::NumberOutOfRange, "default")
            })?))
        }
        Some(toml::Value::Boolean(flag)) => Some(Scalar::Bool(flag)),
        Some(value) => Some(Scalar::Text(section.text_of(value, "default")?)),
    };
    if default.is_some() && !required {
        return Err(section.error(Fault::DefaultWithoutRequired, "default"));
    }
    if default.is_some() && since == 1 {
        return Err(section.error(Fault::DefaultWithoutSince, "default"));
    }
    let was = match section.optional_text("was")? {
        None => None,
        Some(text) => Some(names::field_name(&text).map_err(|fault| section.error(fault, "was"))?),
    };
    let renamed_in = version(section, "renamed_in")?;
    let renamed = match (was, renamed_in) {
        (None, None) => None,
        (Some(was), Some(in_version)) => {
            if in_version <= since {
                return Err(section.error(Fault::HistoryOrder, "renamed_in"));
            }
            Some(Renamed { was, in_version })
        }
        (Some(_), None) => return Err(section.error(Fault::RenameIncomplete, "renamed_in")),
        (None, Some(_)) => return Err(section.error(Fault::RenameIncomplete, "was")),
    };
    let retired_in = version(section, "retired_in")?;
    // A field is retired after it joined and after its rename: a retirement at or before either leaves no live name.
    let renamed_at = renamed.as_ref().map_or(since, |r| r.in_version);
    if retired_in.is_some_and(|retired| retired <= renamed_at) {
        return Err(section.error(Fault::HistoryOrder, "retired_in"));
    }
    Ok(FieldHistory {
        since,
        default,
        renamed,
        retired_in,
    })
}

/// One name a field holds over a span of kind versions: its current name over `[renamed_in or since, retired_in or end)`, and
/// (when renamed) its previous name `was` over `[since, renamed_in)`. One rename per field.
struct Held<'a> {
    name: &'a str,
    from: u32,
    until: u32,
    field: usize,
    is_was: bool,
}

fn held(fields: &[FieldData]) -> Vec<Held<'_>> {
    let mut out = Vec::new();
    for (field, data) in fields.iter().enumerate() {
        let history = &data.history;
        let until = history.retired_in.unwrap_or(u32::MAX);
        match &history.renamed {
            Some(renamed) => {
                out.push(Held {
                    name: &renamed.was,
                    from: history.since,
                    until: renamed.in_version,
                    field,
                    is_was: true,
                });
                out.push(Held {
                    name: &data.name,
                    from: renamed.in_version,
                    until,
                    field,
                    is_was: false,
                });
            }
            None => out.push(Held {
                name: &data.name,
                from: history.since,
                until,
                field,
                is_was: false,
            }),
        }
    }
    out
}

/// The checks that need the kind: no history version above the kind's `version`, and no name held twice at the same time.
/// A name is held by a field over an interval of versions (see [`Held`]); two equal names whose intervals overlap, a `was`
/// that is a live name among them, and two fields with the same `was` over overlapping versions are `was-collides`.
/// `place` is the path of the list the fields came from (`kinds[0].field`).
pub(crate) fn check(fields: &[FieldData], kind_version: u32, place: &str) -> Result<(), FspError> {
    for (at, field) in fields.iter().enumerate() {
        let history = &field.history;
        let versions = [
            (Some(history.since), "since"),
            (history.renamed.as_ref().map(|r| r.in_version), "renamed_in"),
            (history.retired_in, "retired_in"),
        ];
        for (found, key) in versions {
            if found.is_some_and(|v| v > kind_version) {
                return Err(FspError::new(
                    Fault::HistoryVersionAbove,
                    format!("{place}[{at}].{key}"),
                ));
            }
        }
    }
    let held = held(fields);
    for (later, b) in held.iter().enumerate() {
        for a in &held[..later] {
            if a.name == b.name && a.from < b.until && b.from < a.until {
                let (at, key) = if b.is_was {
                    (b.field, "was")
                } else if a.is_was {
                    (a.field, "was")
                } else {
                    (b.field, "name")
                };
                return Err(FspError::new(
                    Fault::WasCollides,
                    format!("{place}[{at}].{key}"),
                ));
            }
        }
    }
    Ok(())
}
