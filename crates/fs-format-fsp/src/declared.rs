//! The question every format declaration answers: "do you handle this media type?".
//!
//! Pattern: Specification - a declaration says whether it handles a media type. The resolver (the module `formats`, which finds what a thing is
//! through the installed formats) asks every declaration, installed or in the catalog, the same question; a new way of matching is a new
//! implementing type. A format package never depends on a module crate, so the question carries the plain media type, not the answer type of the
//! module. A service declaration is asked by host ([`crate::ServiceSpec::serves`]).

use fs_core_format::FormatSpec;
use fs_core_value::MediaType;

/// A declaration that can say whether it handles a media type.
pub trait Declared {
    /// Whether this declaration handles things of this media type. The CALLER must have proven the type from the bytes: ask only with the media
    /// types of counting candidates, which is what `fs_formats_finding::handled_by` does (use it; a name or a claim alone never proves a type).
    fn answers(&self, media_type: &MediaType) -> bool;
}

impl Declared for FormatSpec {
    /// By media type: the one this format declares. Which candidates COUNT (the bytes prove the type, a name or a claim alone never opens a
    /// format) is the module's decision, taken before it asks.
    fn answers(&self, media_type: &MediaType) -> bool {
        self.media_type == *media_type
    }
}
