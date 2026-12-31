//! The declaration of a service without a standard that a connection package serves.
//!
//! Pattern: Value Object (the declaration of a package, carried unchanged by the catalog); the host test is [`ServiceSpec::serves`].

use fs_core_format::{Openness, SpecFault};
use fs_core_value::KindKey;

use crate::HostPattern;

/// A service without a standard that a connection package serves, as the package declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ServiceSpec {
    /// The hosts it serves. Empty for a service people host themselves: the host then comes from the person's
    /// account entry, and this declaration answers no host by itself.
    pub hosts: Vec<HostPattern>,
    /// The kinds it fills or writes from.
    pub shapes: Vec<KindKey>,
    /// It reads from the service.
    pub reads: bool,
    /// It writes to the service.
    pub writes: bool,
    /// It needs an account of the person at the service.
    pub account: bool,
    /// Open or closed.
    pub open: Openness,
    /// Why it is classed so, one line.
    pub open_reason: String,
}

impl ServiceSpec {
    /// A service that is declared closed and does nothing yet; the reader fills the rest.
    #[must_use]
    pub fn new() -> Self {
        Self {
            hosts: Vec::new(),
            shapes: Vec::new(),
            reads: false,
            writes: false,
            account: false,
            open: Openness::Closed,
            open_reason: String::new(),
        }
    }

    /// What is wrong with the declaration itself; empty = it can be carried. The same words as for a format.
    #[must_use]
    pub fn faults(&self) -> Vec<SpecFault> {
        let mut faults = Vec::new();
        if !self.reads && !self.writes {
            faults.push(SpecFault::NoDirection);
        }
        if self.shapes.is_empty() {
            faults.push(SpecFault::NoShape);
        }
        if self.open.is_open() && self.open_reason.trim().is_empty() {
            faults.push(SpecFault::OpenWithoutReason);
        }
        faults
    }

    /// Whether one of its host patterns covers `host`.
    #[must_use]
    pub fn serves(&self, host: &str) -> bool {
        self.hosts.iter().any(|pattern| pattern.matches(host))
    }
}

impl Default for ServiceSpec {
    fn default() -> Self {
        Self::new()
    }
}
