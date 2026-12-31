//! A host name or a pattern for hosts, as a service declaration names them.
//!
//! Pattern: Value Object - one checked text; the only way to make one is [`HostPattern::new`], so every held pattern is well formed.

/// A host name or a pattern for hosts: `api.example.org`, or `*.example.org` for every host below `example.org` (not
/// `example.org` itself). The star stands only as the whole first label and at least two labels follow it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HostPattern(String);

impl HostPattern {
    /// Reads a pattern; upper case is folded. `None` for an empty text, a star anywhere but as the first label, fewer
    /// than two labels after the star, an empty label, or a character other than letters, digits and `-` in a label.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        let starred = text.starts_with("*.");
        let rest = text.strip_prefix("*.").unwrap_or(&text);
        let labels: Vec<&str> = rest.split('.').collect();
        let label = |l: &&str| {
            !l.is_empty()
                && l.len() <= 63
                && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !l.starts_with('-')
                && !l.ends_with('-')
        };
        let enough = !starred || labels.len() >= 2;
        (text.len() <= 253 && enough && labels.iter().all(label)).then_some(Self(text))
    }

    /// Whether `host` is the host or lies below the pattern. Compared label by label, never as a text ending
    /// (`*.example.org` does not match `evilexample.org`).
    #[must_use]
    pub fn matches(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        match self.0.strip_prefix("*.") {
            None => host == self.0,
            Some(base) => host
                .strip_suffix(base)
                .and_then(|front| front.strip_suffix('.'))
                .is_some_and(|front| !front.is_empty()),
        }
    }

    /// The pattern as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
