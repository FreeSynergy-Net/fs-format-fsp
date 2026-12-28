//! The question every format declaration answers: "do you handle what was found?".
//!
//! Pattern: Specification - a declaration says whether it handles a finding. The resolver asks every declaration, installed or
//! in the catalog, the same question; a new way of matching is a new implementing type. A service declaration is asked by host
//! ([`crate::ServiceSpec::serves`]), because a [`Finding`] carries a media type and no host.

use fs_core_format::FormatSpec;
use fs_format_finding::Finding;

/// A declaration that can say whether it handles a finding.
pub trait Declared {
    /// Whether this declaration handles the thing the finding describes.
    fn answers(&self, finding: &Finding) -> bool;
}

impl Declared for FormatSpec {
    /// By media type: a candidate that COUNTS ([`Finding::counting`]) names this type. A name or a claim alone never opens a
    /// format that the bytes do not prove.
    fn answers(&self, finding: &Finding) -> bool {
        finding
            .counting()
            .any(|candidate| candidate.media_type == self.media_type)
    }
}
