//! Why an fsp file is refused, and where.
//!
//! Pattern: Value Object - a [`Fault`] and the key path it happened at.

use std::fmt;

use fs_core_command::{FormatName, Refusal, RefusalCode};
use fs_core_format::one_line;

use crate::{FORMAT_NAME, Fault};

/// The longest key path kept in an error, in bytes; a longer one is cut at a character boundary.
const PLACE_MAX: usize = 256;

/// A refused file: the fault and the key path it happened at (`kinds[1].field[2].name`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FspError {
    fault: Fault,
    place: String,
}

impl FspError {
    pub(crate) fn new(fault: Fault, place: impl Into<String>) -> Self {
        let mut place = place.into();
        place.truncate(place.floor_char_boundary(PLACE_MAX));
        Self { fault, place }
    }

    /// The fault.
    #[must_use]
    pub const fn fault(&self) -> Fault {
        self.fault
    }

    /// The key path (at most 256 bytes, raw: show it only through the display, which escapes it); empty when the fault
    /// is about the whole text.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }

    /// The refusal `fsp-syntax` with the fault and its place as the detail.
    ///
    /// # Panics
    /// Never: the format name is a checked kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        let mut detail = self.to_string();
        detail.truncate(detail.floor_char_boundary(1024));
        Refusal {
            code: RefusalCode::FormatSyntax(format),
            detail: Some(detail),
        }
    }
}

impl fmt::Display for FspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.fault.code(), self.fault.words())?;
        if self.place.is_empty() {
            Ok(())
        } else {
            write!(f, " ({})", one_line(&self.place))
        }
    }
}

impl std::error::Error for FspError {}
