//! The service declaration and the question every format declaration answers: host patterns, faults, and "do you handle what was found?".

use fs_core_format::{FormatSpec, MagicRule, SpecFault};
use fs_format_finding::{PackageId, Source, find};
use fs_core_value::{CheckedName, KindKey, MediaType};
use fs_format_fsp::{Declared, HostPattern, ServiceSpec};

fn media(text: &str) -> MediaType {
    MediaType::parse(text).expect("a media type")
}

fn pattern(text: &str) -> HostPattern {
    HostPattern::new(text).expect("a pattern")
}

#[test]
fn a_star_pattern_covers_the_hosts_below_and_not_the_base_or_a_look_alike() {
    let any = pattern("*.example.org");
    assert!(any.matches("api.example.org"));
    assert!(any.matches("A.B.Example.org."));
    assert!(!any.matches("example.org"));
    assert!(!any.matches("evilexample.org"));
    assert!(pattern("api.example.org").matches("API.example.org"));
    assert!(!pattern("api.example.org").matches("x.api.example.org"));
}

#[test]
fn a_badly_formed_pattern_is_none() {
    for bad in [
        "", "*", "*.org", "a.*.org", "a..org", "-a.org", "a_b.org", "*.", "a.org/x",
    ] {
        assert!(HostPattern::new(bad).is_none(), "{bad}");
    }
    assert_eq!(pattern(" API.Example.org ").as_str(), "api.example.org");
}

#[test]
fn a_new_service_is_closed_and_faulty_until_it_says_what_it_does() {
    let mut service = ServiceSpec::new();
    assert_eq!(service, ServiceSpec::default());
    assert_eq!(
        service.faults(),
        vec![SpecFault::NoDirection, SpecFault::NoShape]
    );
    service.reads = true;
    service.shapes = vec![KindKey::parse("document").expect("a kind key")];
    assert_eq!(service.faults(), Vec::new());
}

#[test]
fn a_service_serves_only_the_hosts_it_names() {
    let mut service = ServiceSpec::new();
    assert!(
        !service.serves("api.example.org"),
        "no host named, nothing served"
    );
    service.hosts = vec![pattern("*.example.org")];
    assert!(service.serves("api.example.org"));
    assert!(!service.serves("example.net"));
}

#[test]
fn a_format_answers_a_finding_only_when_the_bytes_prove_its_type() {
    let mut pdf = FormatSpec::new(media("application/pdf"));
    pdf.reads = true;
    pdf.magic = vec![MagicRule::exact(0, b"%PDF-")];
    let package = PackageId::new("pdf-reader").expect("a package identity");
    let sources = [Source::installed(package, &pdf)];
    let proven = find(&sources, b"%PDF-1.7 ...", Some("a.pdf"), None);
    assert!(pdf.answers(&proven));
    let by_name_only = find(&sources, b"plain text", Some("a.pdf"), None);
    assert!(
        !pdf.answers(&by_name_only),
        "a name never counts against other bytes"
    );
    let other = FormatSpec::new(media("image/png"));
    assert!(!other.answers(&proven));
}
