//! The object kinds a field of basic `object` may hold: value objects of the object family, a closed list the format names.
//!
//! Pattern: Value Object - a closed set; the host stores a value in typed object slots and runs the object's own check on write and read.

/// A value object a field may hold (`basic = "object"`, `object = "<Kind>"`). A new kind is a new variant: every `match` on it stops
/// compiling until it is mapped, so the list never grows by accident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    /// A place: a point on the earth.
    Place,
    /// A bounding box: the area a map shows or a search covers.
    Bounds,
}

impl ObjectKind {
    /// The kind of the word as a sheet writes it (`Place`); `None` for a word the format does not name.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "Place" => Some(Self::Place),
            "Bounds" => Some(Self::Bounds),
            _ => None,
        }
    }

    /// The word a sheet writes for this kind.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Place => "Place",
            Self::Bounds => "Bounds",
        }
    }
}
