//! How far an AI-origin act may go on a kind: the closed ceiling of the sheet word `ai_access`.
//!
//! Pattern: Value Object - three words, one reader.

/// How far an AI-origin act may go on a kind: the ceiling the host enforces against the origin of a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AiAccess {
    /// `no`: no AI-origin act at all (also when the sheet says nothing).
    No,
    /// `read`: AI-origin reads only; an AI-origin write is refused.
    Read,
    /// `write`: AI-origin reads and writes.
    Write,
}

impl AiAccess {
    /// The ceiling of the sheet word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "no" => Some(Self::No),
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            _ => None,
        }
    }
}
