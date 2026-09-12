use super::{map, Reader};
use crate::shared::errors::{public_info, Classified, Kind};
use std::{cell::Cell, collections::BTreeMap};
fn source(items: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    map(items
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect())
}
fn problems<L: Fn(&str) -> Option<String>>(r: &Reader<L>) -> BTreeMap<String, String> {
    public_info(r.check().unwrap_err().classification()).fields
}
#[test]
fn required_secret_presence() {
    for entries in [vec![], vec![("TEXT", ""), ("TOKEN", "")]] {
        let mut r = Reader::new(source(&entries));
        r.required("TEXT");
        r.secret("TOKEN");
        assert_eq!(
            problems(&r),
            BTreeMap::from([
                ("TEXT".into(), "required".into()),
                ("TOKEN".into(), "required".into())
            ])
        );
    }
    let mut r = Reader::new(source(&[("TEXT", " "), ("TOKEN", " \n")]));
    assert_eq!(r.required("TEXT"), " ");
    assert_eq!(r.secret("TOKEN").expose(), " \n");
    assert!(r.check().is_ok());
}
#[test]
fn integer_boundaries_and_canonicalization() {
    for raw in ["-9007199254740991", "9007199254740991", "0", "-0"] {
        let mut r = Reader::new(source(&[("N", raw)]));
        r.int("N", 0, -9007199254740991, 9007199254740991);
        assert_eq!(
            r.manifest().unwrap()[0].value,
            if raw == "-0" { "0" } else { raw }
        );
    }
    for raw in [
        "-9007199254740992",
        "999999999999999999999999",
        "-01",
        "--1",
        "١",
        "1\n",
    ] {
        let mut r = Reader::new(source(&[("N", raw)]));
        r.int("N", 0, -9007199254740991, 9007199254740991);
        assert_eq!(problems(&r)["N"], "invalid_integer");
    }
    let mut r = Reader::new(source(&[("N", "11")]));
    r.int("N", 5, 0, 10);
    assert_eq!(problems(&r)["N"], "out_of_range");
}
#[test]
fn definition_and_lookup_precedence() {
    let calls = Cell::new(0);
    let mut r = Reader::new(|_: &str| {
        calls.set(calls.get() + 1);
        Some("ok".into())
    });
    r.int("BOUNDS", 0, 1, -1);
    r.int("SAFE", 0, -9007199254740992, 10);
    r.enumeration("EMPTY", "ok", &[]);
    r.enumeration("DUP", "ok", &["ok", "ok"]);
    r.enumeration("BLANK", "ok", &["ok", ""]);
    r.string("dummy-private-key", "fallback");
    assert_eq!(calls.get(), 0);
    assert_eq!(problems(&r).len(), 6);
    assert_eq!(problems(&r)["<key>"], "invalid_key");
    r.string("ONCE", "fallback");
    r.string("ONCE", "fallback");
    assert_eq!(calls.get(), 1);
    assert_eq!(problems(&r)["ONCE"], "duplicate_key");
    r.int("BOUNDS", 0, 0, 10);
    assert!(problems(&r).contains_key("BOUNDS"));
}
#[test]
fn boolean_exactness_and_defaults() {
    for raw in ["", "True", "FALSE", "1", "0", " true", "false\n"] {
        let mut r = Reader::new(source(&[("B", raw)]));
        r.boolean("B", true);
        assert_eq!(problems(&r)["B"], "invalid_boolean");
    }
    let mut r = Reader::new(source(&[]));
    assert!(r.boolean("B", true));
    assert_eq!(r.enumeration("E", "one", &["one", "two"]), "one");
    let v = r.manifest().unwrap();
    assert_eq!(v[0].value, "true");
    assert_eq!(v[0].source, "default");
}
#[test]
fn failures_redacted_and_owned() {
    let mut r = Reader::new(source(&[
        ("N", "dummy-private-value"),
        ("E", "dummy-private-value"),
    ]));
    r.int("N", 0, 0, 1);
    r.enumeration("E", "yes", &["yes"]);
    r.required("dummy-private-key");
    let error = r.check().unwrap_err();
    let mut view = public_info(error.classification());
    assert_eq!(view.kind, Kind::Invalid);
    assert_eq!(view.error_type.as_deref(), Some("config.invalid"));
    assert_eq!(view.message, "invalid configuration");
    assert!(!format!("{error:?} {view:?}").contains("dummy-private"));
    view.fields.insert("N".into(), "changed".into());
    assert_eq!(problems(&r)["N"], "invalid_integer");
    assert!(r.manifest().is_err());
}
#[test]
fn empty_manifest_and_declared_settings_only() {
    let r = Reader::new(source(&[]));
    assert!(r.manifest().unwrap().is_empty());
    let mut r = Reader::new(source(&[
        ("UNUSED", "dummy-hidden"),
        ("TOKEN", "dummy-secret"),
        ("B", "true"),
    ]));
    let secret = r.secret("TOKEN");
    r.boolean("B", false);
    r.string("A", "visible");
    let v = r.manifest().unwrap();
    assert_eq!(v.len(), 3);
    assert_eq!(v[0].key, "A");
    assert_eq!(v[1].key, "B");
    assert_eq!(v[2].key, "TOKEN");
    assert!(v[2].secret);
    assert_eq!(v[2].source, "environment");
    assert!(!format!("{v:?}").contains("dummy-"));
    assert_eq!(format!("{secret}"), "[REDACTED]");
}
