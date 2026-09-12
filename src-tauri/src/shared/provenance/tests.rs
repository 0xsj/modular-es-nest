use crate::shared::{
    errors::{Classified, Failure, Kind},
    id::Id,
    provenance::*,
};
use std::{
    cell::Cell,
    error::Error,
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
fn id(n: u32) -> Id {
    Id::parse(&format!("01900000-0000-7000-8000-{n:012x}")).unwrap()
}
fn actor() -> Actor {
    Actor::new(ActorKind::Service, "api".into()).unwrap()
}
fn op() -> Operation {
    Operation::new("demo.export".into()).unwrap()
}
fn root() -> RootSpec {
    RootSpec {
        work_id: None,
        origin: Origin::Startup,
        operation: op(),
        attribution: Attribution::default(),
        executor: actor(),
    }
}
type F = Factory<Box<dyn Fn() -> SystemTime>, Box<dyn FnMut() -> Result<Id, Failure>>>;
struct Harness {
    f: F,
    time: Rc<Cell<SystemTime>>,
    clock: Rc<Cell<u32>>,
    ids: Rc<Cell<u32>>,
}
fn setup() -> Harness {
    let time = Rc::new(Cell::new(UNIX_EPOCH + Duration::from_millis(1000)));
    let clock = Rc::new(Cell::new(0));
    let ids = Rc::new(Cell::new(0));
    let (t, c, g) = (time.clone(), clock.clone(), ids.clone());
    let f = Factory::new(
        Box::new(move || {
            c.set(c.get() + 1);
            t.get()
        }) as Box<dyn Fn() -> SystemTime>,
        Box::new(move || {
            g.set(g.get() + 1);
            Ok(id(g.get()))
        }) as Box<dyn FnMut() -> Result<Id, Failure>>,
    );
    Harness {
        f,
        time,
        clock,
        ids,
    }
}
fn step() -> StepSpec {
    StepSpec {
        work_id: None,
        operation: op(),
        executor: actor(),
        cause: None,
    }
}
fn kind(e: &Failure, t: &str) {
    assert_eq!(
        e.classification().unwrap().error_type,
        Some(format!("provenance.{t}").as_str())
    );
}
#[test]
fn p01_p02_attribution() {
    for s in ["", "a b", "é"] {
        kind(
            &Actor::new(ActorKind::User, s.into()).unwrap_err(),
            "invalid_actor",
        );
    }
    let a = Actor::new(ActorKind::User, "alice".into()).unwrap();
    let b = Actor::new(ActorKind::User, "bob".into()).unwrap();
    let good = Attribution::new(AttributionSpec {
        initiator: Some(a.clone()),
        on_behalf_of: Some(b.clone()),
        tenant: Some("acme".into()),
    })
    .unwrap();
    assert_eq!(good.snapshot().tenant.as_deref(), Some("acme"));
    for spec in [
        AttributionSpec {
            on_behalf_of: Some(b.clone()),
            ..Default::default()
        },
        AttributionSpec {
            initiator: Some(Actor::anonymous()),
            on_behalf_of: Some(b),
            tenant: None,
        },
        AttributionSpec {
            initiator: Some(a.clone()),
            on_behalf_of: Some(a),
            tenant: None,
        },
    ] {
        kind(&Attribution::new(spec).unwrap_err(), "invalid_attribution");
    }
    assert!(Attribution::default().snapshot().initiator.is_none());
    assert_eq!(Actor::anonymous().kind(), ActorKind::Anonymous);
}
#[test]
fn p03_p04_p05_p06_p07_p08_p09_transitions() {
    let mut h = setup();
    let mut spec = root();
    spec.attribution = Attribution::new(AttributionSpec {
        tenant: Some("acme".into()),
        ..Default::default()
    })
    .unwrap();
    let a = h.f.open(spec).unwrap();
    let s = a.snapshot();
    assert_eq!(
        (s.scope_id, s.work.work_id, s.work.correlation_id),
        (id(1), id(1), id(1))
    );
    assert_eq!((s.attempt, s.work.depth), (1, Some(0)));
    assert_eq!((h.clock.get(), h.ids.get()), (1, 1));
    let child = h.f.child(&a, step()).unwrap().snapshot();
    assert_eq!(child.work.causation.unwrap().id(), s.scope_id);
    assert_eq!(child.work.depth, Some(1));
    assert_eq!(
        child.work.attribution.snapshot().tenant.as_deref(),
        Some("acme")
    );
    let before = h.ids.get();
    let cause = Reference::new(ReferenceKind::Event, id(90)).unwrap();
    let work = prepare(
        &a,
        WorkSpec {
            work_id: id(50),
            operation: op(),
            cause: Some(cause),
        },
    )
    .unwrap();
    assert_eq!((h.clock.get(), h.ids.get()), (before, before));
    let b =
        h.f.execute(
            &work,
            ExecutionSpec {
                executor: actor(),
                attempt: 1,
            },
        )
        .unwrap();
    h.time.set(UNIX_EPOCH + Duration::from_millis(2000));
    let worker = Actor::new(ActorKind::Service, "worker".into()).unwrap();
    let retry = h.f.retry(&b, worker).unwrap().snapshot();
    assert_eq!(retry.work.work_id, id(50));
    assert_eq!(retry.work.causation, Some(cause));
    assert_eq!(retry.previous_attempt, Some(b.snapshot().scope_id));
    assert_eq!(retry.attempt, 2);
    assert_eq!(retry.executor.identity(), "worker");
    assert_eq!(retry.started_at, h.time.get());
    let other = h.f.retry(&b, actor()).unwrap().snapshot();
    assert_eq!(other.attempt, 2);
    assert_ne!(other.scope_id, retry.scope_id);
    let resumed =
        h.f.execute(
            &work,
            ExecutionSpec {
                executor: actor(),
                attempt: 3,
            },
        )
        .unwrap()
        .snapshot();
    assert!(resumed.previous_attempt.is_none());
    let mut explicit = root();
    explicit.work_id = Some(id(80));
    let x = h.f.open(explicit).unwrap().snapshot();
    assert_eq!(x.work.work_id, id(80));
    assert_eq!(x.work.correlation_id, x.scope_id);
}
#[test]
fn p10_p11_bounds_and_wall() {
    let mut h = setup();
    let a = h.f.open(root()).unwrap();
    let mut snap = a.snapshot();
    snap.attempt = u32::MAX;
    let max = restore_scope(snap).unwrap();
    kind(&h.f.retry(&max, actor()).unwrap_err(), "attempt_exhausted");
    assert_eq!((h.clock.get(), h.ids.get()), (1, 1));
    let mut snap = a.snapshot();
    snap.work.depth = Some(u32::MAX);
    snap.work.causation = Some(Reference::new(ReferenceKind::Event, id(90)).unwrap());
    let max = restore_scope(snap).unwrap();
    kind(&h.f.child(&max, step()).unwrap_err(), "depth_exhausted");
    h.time.set(UNIX_EPOCH + Duration::from_millis(1));
    assert!(h.f.child(&a, step()).unwrap().snapshot().started_at < a.snapshot().started_at);
}
#[test]
fn p12_p23_failure_effects() {
    let mut h = setup();
    let mut bad = root();
    bad.executor = Actor::anonymous();
    kind(&h.f.open(bad).unwrap_err(), "invalid_actor");
    assert_eq!((h.clock.get(), h.ids.get()), (0, 0));
    h.time.set(UNIX_EPOCH - Duration::from_millis(1));
    kind(&h.f.open(root()).unwrap_err(), "invalid_time");
    assert_eq!(h.ids.get(), 0);
    let mut f = Factory::new(
        || UNIX_EPOCH,
        || {
            Err(Failure::new(Kind::Unavailable, "entropy")
                .with_type("id.entropy")
                .with_source(std::io::Error::other("source")))
        },
    );
    let e = f.open(root()).unwrap_err();
    assert_eq!(e.classification().unwrap().kind, Kind::Unavailable);
    assert_eq!(e.classification().unwrap().error_type, Some("id.entropy"));
    assert!(e
        .source()
        .unwrap()
        .downcast_ref::<std::io::Error>()
        .is_some());
    let mut f = Factory::new(|| UNIX_EPOCH, || Ok(id(1)));
    let a = f.open(root()).unwrap();
    kind(&f.child(&a, step()).unwrap_err(), "invalid_generated_id");
}
#[test]
fn p18_p19_snapshots() {
    let mut h = setup();
    let a = h.f.open(root()).unwrap();
    let original = a.snapshot();
    let mut changed = a.snapshot();
    changed.work.depth = Some(9);
    assert_eq!(a.snapshot(), original);
    let mut bad = original.clone();
    bad.attempt = 0;
    kind(&restore_scope(bad).unwrap_err(), "invalid_attempt");
    let mut bad = original.clone();
    bad.previous_attempt = Some(bad.scope_id);
    kind(&restore_scope(bad).unwrap_err(), "invalid_scope");
    let mut work = original.work;
    work.causation = Some(Reference::new(ReferenceKind::Work, work.work_id).unwrap());
    assert!(restore_work(work).is_err());
}

#[test]
fn vocabulary_boundaries() {
    for name in [
        "".to_owned(),
        "A".into(),
        "1run".into(),
        "run work".into(),
        "é".into(),
        "a".repeat(129),
    ] {
        kind(&Operation::new(name).unwrap_err(), "invalid_operation");
    }
    let name = "a".repeat(128);
    assert_eq!(Operation::new(name.clone()).unwrap().as_str(), name);
    for k in [ActorKind::User, ActorKind::Service, ActorKind::System] {
        assert_eq!(Actor::new(k, "local:desktop".into()).unwrap().kind(), k);
    }
    for k in [
        ReferenceKind::Scope,
        ReferenceKind::Work,
        ReferenceKind::Event,
    ] {
        let r = Reference::new(k, id(9)).unwrap();
        assert_eq!((r.kind(), r.id()), (k, id(9)));
    }
    kind(
        &Attribution::new(AttributionSpec {
            tenant: Some("".into()),
            ..Default::default()
        })
        .unwrap_err(),
        "invalid_attribution",
    );
}
#[test]
fn unknown_restored_ancestry() {
    let mut h = setup();
    let a = h.f.open(root()).unwrap();
    let mut s = a.snapshot();
    s.work.correlation_source = CorrelationSource::External;
    s.work.depth = None;
    s.work.origin = None;
    let restored = restore_scope(s.clone()).unwrap();
    let w = h.f.child(&restored, step()).unwrap().snapshot().work;
    assert_eq!(
        (w.depth, w.origin, w.correlation_source, w.correlation_id),
        (
            None,
            None,
            CorrelationSource::External,
            s.work.correlation_id
        )
    );
}
#[test]
fn time_normalization_and_bounds() {
    let mut h = setup();
    for origin in [
        Origin::Request,
        Origin::Schedule,
        Origin::Backfill,
        Origin::Startup,
    ] {
        let mut spec = root();
        spec.origin = origin;
        h.time.set(UNIX_EPOCH + Duration::from_nanos(1999999));
        assert_eq!(
            h.f.open(spec).unwrap().snapshot().started_at,
            UNIX_EPOCH + Duration::from_millis(1)
        );
    }
    let before = h.ids.get();
    h.time.set(UNIX_EPOCH + Duration::from_millis(1 << 48));
    kind(&h.f.open(root()).unwrap_err(), "invalid_time");
    assert_eq!(h.ids.get(), before);
    h.time
        .set(UNIX_EPOCH + Duration::from_millis((1 << 48) - 1) + Duration::from_nanos(999999));
    assert_eq!(
        h.f.open(root()).unwrap().snapshot().started_at,
        UNIX_EPOCH + Duration::from_millis((1 << 48) - 1)
    );
}
#[test]
fn restore_rejects_combinations() {
    let mut h = setup();
    let a = h.f.open(root()).unwrap();
    let mut s = a.snapshot();
    s.work.causation = Some(Reference::new(ReferenceKind::Scope, s.scope_id).unwrap());
    s.work.depth = Some(1);
    kind(&restore_scope(s).unwrap_err(), "invalid_scope");
    let mut s = a.snapshot();
    s.work.depth = Some(1);
    kind(&restore_scope(s).unwrap_err(), "invalid_depth");
    let mut s = a.snapshot();
    s.previous_attempt = Some(id(99));
    kind(&restore_scope(s).unwrap_err(), "invalid_scope");
    let mut s = a.snapshot();
    s.executor = Actor::anonymous();
    kind(&restore_scope(s).unwrap_err(), "invalid_actor");
    let retry = h.f.retry(&a, actor()).unwrap();
    let original = retry.snapshot();
    let restored = restore_scope(original.clone()).unwrap();
    let mut output = restored.snapshot();
    output.previous_attempt = Some(id(99));
    output.work.depth = Some(9);
    assert_eq!(restored.snapshot(), original);
}
#[test]
fn refusals_have_no_effects_and_retry_preserves_work() {
    let mut h = setup();
    let a = h.f.open(root()).unwrap();
    let before = h.ids.get();
    let mut s = step();
    s.work_id = Some(a.snapshot().work.work_id);
    kind(&h.f.child(&a, s).unwrap_err(), "invalid_work");
    kind(
        &h.f.execute(
            a.work_context(),
            ExecutionSpec {
                executor: actor(),
                attempt: 0,
            },
        )
        .unwrap_err(),
        "invalid_attempt",
    );
    assert_eq!((h.clock.get(), h.ids.get()), (before, before));
    let retry =
        h.f.retry(&a, Actor::new(ActorKind::System, "desktop".into()).unwrap())
            .unwrap();
    assert_eq!(a.snapshot().work, retry.snapshot().work);
    let mut fixed = Factory::new(|| UNIX_EPOCH, || Ok(a.snapshot().scope_id));
    kind(
        &fixed.retry(&a, actor()).unwrap_err(),
        "invalid_generated_id",
    );
}
#[test]
fn existing_clock_and_sequence_integration() {
    use crate::shared::{
        clock::{Clock, Fixed},
        id::Sequence,
    };
    let c = Fixed::new(UNIX_EPOCH + Duration::from_millis(1000));
    let mut seq = Sequence::new(&[id(1), id(2)]);
    let mut f = Factory::new(|| c.now(), || seq.new_id());
    let a = f.open(root()).unwrap();
    let b = f.retry(&a, actor()).unwrap();
    assert_eq!(b.snapshot().scope_id, id(2));
    assert_eq!(
        f.retry(&b, actor())
            .unwrap_err()
            .classification()
            .unwrap()
            .error_type,
        Some("id.sequence_exhausted")
    );
}
