use super::{public_info, Classification, Classified, Context, Failure, Kind};
use std::{collections::BTreeMap, error::Error, fmt};

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn projection_and_internal_redaction() {
    for &kind in Kind::all() {
        let f = Failure::new(kind, "safe message")
            .with_type("workspace.name_taken")
            .with_field("name", "taken")
            .with_detail("sql", "private")
            .with_source(Failure::new(Kind::Internal, "private source"));
        let p = public_info(f.classification());
        if kind == Kind::Internal {
            assert_eq!(p.kind, Kind::Internal);
            assert_eq!(p.message, "internal error");
            assert!(p.error_type.is_none());
            assert!(p.fields.is_empty());
        } else {
            assert_eq!(p.kind, kind);
            assert_eq!(p.message, "safe message");
            assert_eq!(p.error_type.as_deref(), Some("workspace.name_taken"));
            assert_eq!(p.fields, map(&[("name", "taken")]));
        }
        assert_eq!(f.details()["sql"], "private");
        assert_eq!(
            f.classification().unwrap().error_type,
            Some("workspace.name_taken")
        );
    }
}

#[test]
fn empty_values_and_snapshot_ownership() {
    let f = Failure::new(Kind::Invalid, "")
        .with_type("old")
        .with_type("")
        .with_fields(map(&[("a", "first"), ("keep", "yes")]))
        .with_field("a", "second")
        .with_details(map(&[("a", "private"), ("keep", "private keep")]))
        .with_detail("a", "second private");
    let mut p = public_info(f.classification());
    assert_eq!(p.message, "request failed");
    assert!(p.error_type.is_none());
    assert_eq!(p.fields, map(&[("a", "second"), ("keep", "yes")]));
    assert_eq!(
        f.details(),
        &map(&[("a", "second private"), ("keep", "private keep")])
    );
    p.fields.insert("a".into(), "snapshot edit".into());
    assert_eq!(public_info(f.classification()).fields["a"], "second");
    let empty = Context::new("operation", f);
    assert!(public_info(empty.classification()).error_type.is_none());
}

#[test]
fn moved_input_maps_and_repeated_merges() {
    let input = map(&[("a", "one"), ("keep", "yes")]);
    let mut retained = input.clone();
    let f = Failure::new(Kind::Invalid, "safe")
        .with_fields(input)
        .with_fields(map(&[("a", "two"), ("new", "three")]))
        .with_details(map(&[("a", "private"), ("keep", "yes")]))
        .with_details(map(&[("a", "new private")]))
        .with_fields(BTreeMap::new())
        .with_details(BTreeMap::new());
    retained.insert("a".into(), "caller edit".into());
    assert_eq!(
        public_info(f.classification()).fields,
        map(&[("a", "two"), ("keep", "yes"), ("new", "three")])
    );
    assert_eq!(f.details(), &map(&[("a", "new private"), ("keep", "yes")]));
}

#[derive(Debug)]
enum Domain {
    NameTaken { name: String },
}
impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("local diagnostic")
    }
}
impl Error for Domain {}
impl Classified for Domain {
    fn classification(&self) -> Option<Classification<'_>> {
        Some(Classification {
            kind: Kind::Conflict,
            error_type: Some("workspace.name_taken"),
            message: "name taken",
            fields: None,
        })
    }
}

#[test]
fn typed_context_retains_domain_case() {
    let ctx = Context::new(
        "rename",
        Domain::NameTaken {
            name: "Desk".into(),
        },
    );
    assert_eq!(
        public_info(ctx.classification()).error_type.as_deref(),
        Some("workspace.name_taken")
    );
    assert_eq!(ctx.to_string(), "rename");
    assert!(matches!(ctx.inner(),Domain::NameTaken{name} if name=="Desk"));
    assert!(
        matches!(ctx.source().unwrap().downcast_ref::<Domain>().unwrap(),Domain::NameTaken{name} if name=="Desk")
    );
    assert!(matches!(ctx.into_inner(),Domain::NameTaken{name} if name=="Desk"));
}

#[test]
fn explicit_translation_selects_one_frame() {
    let inner = Failure::new(Kind::Invalid, "inner safe")
        .with_type("inner.type")
        .with_field("inner", "bad")
        .with_detail("inner", "private");
    let outer = Failure::new(Kind::Conflict, "outer safe").with_source(inner);
    let p = public_info(outer.classification());
    assert_eq!(p.kind, Kind::Conflict);
    assert_eq!(p.message, "outer safe");
    assert!(p.error_type.is_none());
    assert!(p.fields.is_empty());
    assert!(outer.details().is_empty());
    assert_eq!(
        outer
            .source()
            .unwrap()
            .downcast_ref::<Failure>()
            .unwrap()
            .kind(),
        Kind::Invalid
    );
}

#[test]
fn source_replacement_and_box_preserve_metadata() {
    let f = Failure::new(Kind::Conflict, "safe")
        .with_type("domain.condition")
        .with_field("a", "b")
        .with_detail("x", "y")
        .with_source(Failure::new(Kind::Canceled, "old"));
    let before = public_info(f.classification());
    let f = f.with_source(Failure::new(Kind::Timeout, "second"));
    assert_eq!(public_info(f.classification()), before);
    assert_eq!(f.details()["x"], "y");
    assert_eq!(
        f.source()
            .unwrap()
            .downcast_ref::<Failure>()
            .unwrap()
            .kind(),
        Kind::Timeout
    );
    let boxed: Box<dyn Error + Send + Sync> = Box::new(Domain::NameTaken {
        name: "Desk".into(),
    });
    let f = f.with_boxed_source(boxed);
    assert_eq!(public_info(f.classification()), before);
    assert_eq!(f.details()["x"], "y");
    assert!(
        matches!(f.source().unwrap().downcast_ref::<Domain>().unwrap(),Domain::NameTaken{name} if name=="Desk")
    );
}

#[derive(Debug)]
struct Unknown;
impl fmt::Display for Unknown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("private timeout")
    }
}
impl Error for Unknown {}
impl Classified for Unknown {}

#[test]
fn unknown_and_success_remain_distinct() {
    let unknown = Context::new("private op", Unknown);
    assert!(unknown.classification().is_none());
    let p = public_info(unknown.classification());
    assert_eq!(p.kind, Kind::Internal);
    assert_eq!(p.message, "internal error");
    assert!(p.fields.is_empty());
    assert!(p.error_type.is_none());
    let success: Result<Option<u8>, Unknown> = Ok(None);
    let unchanged = success.map_err(|e| Context::new("op", e));
    assert!(matches!(unchanged, Ok(None)));
}

#[derive(Debug)]
struct Aggregate(Vec<Box<dyn Classified>>);
impl fmt::Display for Aggregate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("private batch")
    }
}
impl Error for Aggregate {
    // A diagnostic first source must not implicitly become a classification.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.first().map(|e| e.as_ref() as &dyn Error)
    }
}
impl Classified for Aggregate {}

#[test]
fn aggregate_order_does_not_classify() {
    for reverse in [false, true] {
        let mut items: Vec<Box<dyn Classified>> = vec![
            Box::new(Failure::new(Kind::Timeout, "safe")),
            Box::new(Unknown),
        ];
        if reverse {
            items.reverse();
        }
        let agg = Aggregate(items);
        assert_eq!(agg.0.len(), 2);
        assert!(agg.classification().is_none());
        assert_eq!(public_info(agg.classification()).message, "internal error");
    }
}

#[test]
fn cancellation_and_timeout_survive_context() {
    for kind in [Kind::Canceled, Kind::Timeout] {
        let ctx = Context::new(
            "operation",
            Failure::new(kind, "safe")
                .with_detail("key", "private")
                .with_source(Unknown),
        );
        assert_eq!(public_info(ctx.classification()).kind, kind);
        assert!(ctx
            .inner()
            .source()
            .unwrap()
            .downcast_ref::<Unknown>()
            .is_some());
        assert_eq!(ctx.inner().details()["key"], "private");
    }
}

#[test]
fn borrowed_classification_is_copied_and_normalized() {
    let mut fields = map(&[("name", "bad")]);
    let p = public_info(Some(Classification {
        kind: Kind::Invalid,
        error_type: Some(""),
        message: "safe",
        fields: Some(&fields),
    }));
    fields.insert("name".into(), "changed".into());
    assert_eq!(p.fields["name"], "bad");
    assert!(p.error_type.is_none());
}
