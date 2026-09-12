use super::{Failure, Kind};
use std::{collections::HashSet, error::Error, fmt};

const VOCABULARY: [(&str, Kind); 10] = [
    ("unauthenticated", Kind::Unauthenticated),
    ("forbidden", Kind::Forbidden),
    ("rate_limited", Kind::RateLimited),
    ("unavailable", Kind::Unavailable),
    ("timeout", Kind::Timeout),
    ("canceled", Kind::Canceled),
    ("internal", Kind::Internal),
    ("not_found", Kind::NotFound),
    ("invalid", Kind::Invalid),
    ("conflict", Kind::Conflict),
];

#[test]
fn canonical_kinds() {
    let actual: HashSet<_> = Kind::all().iter().map(|k| k.as_str()).collect();
    let expected: HashSet<_> = VOCABULARY.iter().map(|(name, _)| *name).collect();
    assert_eq!(Kind::all().len(), 10);
    assert_eq!(actual, expected);
    for (name, kind) in VOCABULARY {
        assert_eq!(kind.as_str(), name);
        assert_eq!(Kind::parse(name), Some(kind));
    }
}

#[test]
fn reject_noncanonical_names() {
    for input in ["", "unknown", "deadline", "time\0out", "ｔimeout"] {
        assert_eq!(Kind::parse(input), None);
    }
    for (name, _) in VOCABULARY {
        for input in [name.to_uppercase(), format!(" {name}"), format!("{name}\n")] {
            assert_eq!(Kind::parse(&input), None);
        }
    }
}

#[test]
fn construction_and_diagnostics() {
    for (_, kind) in VOCABULARY {
        for message in ["", "diagnostic", "Δ\nraw\0text"] {
            let failure = Failure::new(kind, message);
            assert_eq!(failure.kind(), kind);
            assert_eq!(failure.diagnostic(), message);
            assert_eq!(failure.to_string(), message);
            assert!(failure.source().is_none());
        }
    }
}

#[derive(Debug)]
struct Foreign(u8);
impl fmt::Display for Foreign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("timeout")
    }
}
impl Error for Foreign {}

#[test]
fn classified_cause_preserves_outer_meaning() {
    let failure =
        Failure::new(Kind::Conflict, "outer").with_source(Failure::new(Kind::Timeout, "inner"));
    assert_eq!(failure.kind(), Kind::Conflict);
    assert_eq!(failure.diagnostic(), "outer");
    let inner = failure.source().unwrap().downcast_ref::<Failure>().unwrap();
    assert_eq!(inner.kind(), Kind::Timeout);
    assert_eq!(inner.diagnostic(), "inner");
}

#[test]
fn foreign_text_does_not_classify() {
    let failure = Failure::new(Kind::Invalid, "outer").with_source(Foreign(7));
    assert_eq!(failure.kind(), Kind::Invalid);
    assert_eq!(failure.diagnostic(), "outer");
    assert_eq!(
        failure
            .source()
            .unwrap()
            .downcast_ref::<Foreign>()
            .unwrap()
            .0,
        7
    );
}

#[test]
fn equal_looking_occurrences_retain_distinct_sources() {
    let a = Failure::new(Kind::Internal, "same").with_source(Foreign(1));
    let b = Failure::new(Kind::Internal, "same").with_source(Foreign(2));
    assert!(!std::ptr::eq(&a, &b));
    assert_eq!(a.source().unwrap().downcast_ref::<Foreign>().unwrap().0, 1);
    assert_eq!(b.source().unwrap().downcast_ref::<Foreign>().unwrap().0, 2);
    // API review additionally checks that Failure has no value equality impl.
}

#[test]
fn replacing_source_drops_previous_chain() {
    let failure = Failure::new(Kind::Unavailable, "outer")
        .with_source(Failure::new(Kind::Canceled, "old"))
        .with_source(Foreign(42));
    assert_eq!(failure.kind(), Kind::Unavailable);
    assert_eq!(failure.diagnostic(), "outer");
    let source = failure.source().unwrap();
    assert!(source.downcast_ref::<Failure>().is_none());
    assert_eq!(source.downcast_ref::<Foreign>().unwrap().0, 42);
    assert!(source.source().is_none());
}

#[test]
fn failure_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Failure>();
}

#[test]
fn display_excludes_source() {
    let failure = Failure::new(Kind::Internal, "outer")
        .with_source(Failure::new(Kind::Forbidden, "private source"));
    assert_eq!(format!("{failure}"), "outer");
    assert_eq!(failure.source().unwrap().to_string(), "private source");
    assert_eq!(
        Failure::new(Kind::Internal, "")
            .with_source(Foreign(1))
            .to_string(),
        ""
    );
}
