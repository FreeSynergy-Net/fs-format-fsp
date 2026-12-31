//! A TOML table read key by key, so that every key left over is an unknown key.
//!
//! Pattern: Cursor - each read removes a key; `finish` refuses what remains. Every text and every list is bounded here.

use toml::{Table, Value};

use crate::{Fault, FspError, MAX_ENTRIES, MAX_VALUE};

/// A table with its path, for the places of refusals.
pub(crate) struct Section {
    table: Table,
    path: String,
}

impl Section {
    pub(crate) fn new(table: Table, path: impl Into<String>) -> Self {
        Self {
            table,
            path: path.into(),
        }
    }

    pub(crate) fn place(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }

    pub(crate) fn error(&self, fault: Fault, key: &str) -> FspError {
        FspError::new(fault, self.place(key))
    }

    pub(crate) fn has(&self, key: &str) -> bool {
        self.table.contains_key(key)
    }

    pub(crate) fn take(&mut self, key: &str) -> Result<Value, FspError> {
        self.table
            .remove(key)
            .ok_or_else(|| self.error(Fault::KeyMissing, key))
    }

    pub(crate) fn optional(&mut self, key: &str) -> Option<Value> {
        self.table.remove(key)
    }

    /// A required text of at most [`MAX_VALUE`] bytes.
    pub(crate) fn text(&mut self, key: &str) -> Result<String, FspError> {
        let value = self.take(key)?;
        self.text_of(value, key)
    }

    /// An optional text of at most [`MAX_VALUE`] bytes.
    pub(crate) fn optional_text(&mut self, key: &str) -> Result<Option<String>, FspError> {
        match self.optional(key) {
            None => Ok(None),
            Some(value) => self.text_of(value, key).map(Some),
        }
    }

    pub(crate) fn text_of(&self, value: Value, key: &str) -> Result<String, FspError> {
        match value {
            Value::String(text) if text.len() > MAX_VALUE => {
                Err(self.error(Fault::ValueTooLong, key))
            }
            Value::String(text) => Ok(text),
            _ => Err(self.error(Fault::TypeWrong, key)),
        }
    }

    /// An optional boolean; missing is `false`.
    pub(crate) fn flag(&mut self, key: &str) -> Result<bool, FspError> {
        match self.optional(key) {
            None => Ok(false),
            Some(Value::Boolean(flag)) => Ok(flag),
            Some(_) => Err(self.error(Fault::TypeWrong, key)),
        }
    }

    /// An optional whole number within `low..=high`.
    pub(crate) fn number(
        &mut self,
        key: &str,
        low: i64,
        high: i64,
    ) -> Result<Option<i64>, FspError> {
        match self.optional(key) {
            None => Ok(None),
            Some(Value::Integer(n)) if (low..=high).contains(&n) => Ok(Some(n)),
            Some(Value::Integer(_)) => Err(self.error(Fault::NumberOutOfRange, key)),
            Some(_) => Err(self.error(Fault::TypeWrong, key)),
        }
    }

    pub(crate) fn section(&mut self, key: &str) -> Result<Self, FspError> {
        match self.take(key)? {
            Value::Table(table) => Ok(Self::new(table, self.place(key))),
            _ => Err(self.error(Fault::TypeWrong, key)),
        }
    }

    /// The list under `key` (at most `max` entries); a missing key is an empty list.
    pub(crate) fn list(&mut self, key: &str, max: usize) -> Result<Vec<Value>, FspError> {
        match self.optional(key) {
            None => Ok(Vec::new()),
            Some(Value::Array(items)) if items.len() > max => Err(self.error(Fault::TooMany, key)),
            Some(Value::Array(items)) => Ok(items),
            Some(_) => Err(self.error(Fault::TypeWrong, key)),
        }
    }

    /// The array of tables under `key` (at most `max`); a missing key is an empty list.
    pub(crate) fn sections(&mut self, key: &str, max: usize) -> Result<Vec<Self>, FspError> {
        let items = self.list(key, max)?;
        let place = self.place(key);
        items
            .into_iter()
            .enumerate()
            .map(|(at, item)| match item {
                Value::Table(table) => Ok(Self::new(table, format!("{place}[{at}]"))),
                _ => Err(FspError::new(Fault::TypeWrong, place.clone())),
            })
            .collect()
    }

    /// The list of texts under `key` (at most [`MAX_ENTRIES`]); a missing key is an empty list.
    pub(crate) fn texts(&mut self, key: &str) -> Result<Vec<String>, FspError> {
        let items = self.list(key, MAX_ENTRIES)?;
        items
            .into_iter()
            .map(|item| self.text_of(item, key))
            .collect()
    }

    /// The keys left, in sheet order, with their values (for a table whose keys are data, as a `sees` flag).
    pub(crate) fn into_entries(self) -> (Vec<(String, Value)>, String) {
        (self.table.into_iter().collect(), self.path)
    }

    /// Refuse the first of `keys` that is present, with `fault` (a section of another role, said by its own name).
    pub(crate) fn refuse_any(&self, keys: &[&str], fault: Fault) -> Result<(), FspError> {
        match keys.iter().find(|key| self.has(key)) {
            None => Ok(()),
            Some(key) => Err(self.error(fault, key)),
        }
    }

    /// Refuse the first key nobody took.
    pub(crate) fn finish(self) -> Result<(), FspError> {
        match self.table.keys().next() {
            None => Ok(()),
            Some(key) => Err(self.error(Fault::KeyUnknown, key)),
        }
    }
}
