use super::*;
use crate::shared::{
    clock::{Clock, Fixed},
    errors::Classified,
};
use std::{
    io::{self, Write},
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
fn log_for(s: Arc<dyn Sink>) -> Logger {
    Logger::new(
        || UNIX_EPOCH + Duration::from_millis(1000),
        s,
        "atelier".into(),
        Level::Info,
    )
    .unwrap()
}
#[test]
fn configuration() {
    for s in ["INFO", " info", "", "trace"] {
        assert!(Level::parse(s).is_err())
    }
    for l in [Level::Debug, Level::Info, Level::Warn, Level::Error] {
        assert_eq!(Level::parse(l.as_str()).unwrap(), l)
    }
    assert!(Logger::new(
        || UNIX_EPOCH,
        Arc::new(Memory::default()),
        "".into(),
        Level::Info
    )
    .is_err());
}
#[test]
fn filtering_and_time() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let m = Arc::new(Memory::default());
    let log = Logger::new(
        move || {
            c.fetch_add(1, Ordering::SeqCst);
            UNIX_EPOCH
        },
        m.clone(),
        "app".into(),
        Level::Warn,
    )
    .unwrap();
    log.log(Level::Info, "filtered", Fields::new()).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    log.log(Level::Warn, "kept", Fields::new()).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let d = Logger::new(
        || panic!("discard clock"),
        Arc::new(Discard),
        "app".into(),
        Level::Debug,
    )
    .unwrap();
    d.log(Level::Error, "discard", Fields::new()).unwrap();
    let bad = Logger::new(
        || UNIX_EPOCH - Duration::from_nanos(1),
        m.clone(),
        "app".into(),
        Level::Info,
    )
    .unwrap();
    assert!(bad.log(Level::Info, "bad", Fields::new()).is_err());
    assert_eq!(m.records().len(), 1);
}
#[test]
fn binding_and_ownership() {
    let m = Arc::new(Memory::default());
    let parent = log_for(m.clone());
    let f = Fields::from([
        ("x".into(), Value::Int(1)),
        ("token".into(), Value::secret(&Secret::new("PRIVATE"))),
    ]);
    let child = parent.with(f);
    child
        .log(
            Level::Info,
            "child",
            Fields::from([
                ("x".into(), Value::Int(2)),
                ("service".into(), Value::Text("spoof".into())),
            ]),
        )
        .unwrap();
    parent.log(Level::Info, "parent", Fields::new()).unwrap();
    let mut r = m.records();
    assert_eq!(r[0].fields["x"], Value::Int(2));
    assert_eq!(r[0].service, "atelier");
    assert_eq!(r[0].fields["token"], Value::Text("[REDACTED]".into()));
    assert!(r[1].fields.is_empty());
    r[0].fields.clear();
    assert!(!m.records()[0].fields.is_empty());
}
#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);
impl Write for Buffer {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[test]
fn console_and_swap() {
    let b = Buffer::default();
    let log = log_for(Arc::new(Console::new(b.clone())));
    log.log(
        Level::Info,
        "line\n\x1b[31m",
        Fields::from([("token".into(), Value::secret(&Secret::new("PRIVATE")))]),
    )
    .unwrap();
    log.flush().unwrap();
    let s = String::from_utf8(b.0.lock().unwrap().clone()).unwrap();
    assert_eq!(s.matches('\n').count(), 1);
    assert!(!s.contains('\x1b'));
    assert!(!s.contains("PRIVATE"));
    assert!(s.contains("REDACTED"));
}
#[test]
fn safe_errors() {
    let m = Arc::new(Memory::default());
    let log = log_for(m.clone());
    let raw = io::Error::other("PRIVATE");
    let internal = Failure::new(Kind::Internal, "PRIVATE")
        .with_type("private.type")
        .with_field("secret", "PRIVATE");
    let safe = Failure::new(Kind::Invalid, "bad input")
        .with_type("input.invalid")
        .with_source(io::Error::other("PRIVATE"))
        .with_field("name", "required");
    for e in [
        ErrorInfo::unknown(&raw),
        ErrorInfo::classified(&internal),
        ErrorInfo::classified(&safe),
    ] {
        log.with_error(Some(e))
            .log(Level::Info, "error", Fields::new())
            .unwrap();
    }
    log.with_error(Some(ErrorInfo::classified(&safe)))
        .with_error(None)
        .log(Level::Info, "clear", Fields::new())
        .unwrap();
    let r = m.records();
    assert_eq!(r[0].error["classified"], Value::Bool(false));
    assert_eq!(r[1].error["message"], Value::Text("internal error".into()));
    assert!(r[1].error_fields.is_empty());
    assert_eq!(r[2].error["has_cause"], Value::Bool(true));
    assert_eq!(r[2].error_fields["name"], Value::Text("required".into()));
    assert!(r[3].error.is_empty());
}
#[test]
fn provenance() {
    use crate::shared::{
        id::{Id, Sequence},
        provenance as p,
    };
    let i = Id::parse("01900000-0000-7000-8000-000000000001").unwrap();
    let c = Fixed::new(UNIX_EPOCH + Duration::from_millis(5));
    let mut ids = Sequence::new(&[i]);
    let mut f = p::Factory::new(|| c.now(), || ids.new_id());
    let scope = f
        .open(p::RootSpec {
            work_id: None,
            origin: p::Origin::Startup,
            operation: p::Operation::new("app.start".into()).unwrap(),
            attribution: p::Attribution::default(),
            executor: p::Actor::new(p::ActorKind::System, "desktop".into()).unwrap(),
        })
        .unwrap();
    let m = Arc::new(Memory::default());
    log_for(m.clone())
        .with_scope(&scope)
        .log(Level::Info, "start", Fields::new())
        .unwrap();
    let r = &m.records()[0];
    assert_eq!(r.scope["scope_id"], Value::Text(i.to_string()));
    assert_eq!(r.scope["started_at_ms"], Value::Int(5));
    assert_eq!(r.timestamp_ms, 1000);
    assert!(!r.scope.contains_key("tenant"));
}
struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "write"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush"))
    }
}
#[test]
fn delivery_failure() {
    let log = log_for(Arc::new(Console::new(Broken)));
    let e = log.log(Level::Info, "test", Fields::new()).unwrap_err();
    assert_eq!(e.classification().unwrap().error_type, Some("logger.sink"));
    assert_eq!(
        e.source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
    assert!(log.flush().is_err());
}
#[test]
fn concurrent() {
    let m = Arc::new(Memory::default());
    let log = log_for(m.clone());
    let handles: Vec<_> = (0..10)
        .map(|_| {
            let l = log.clone();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    l.log(Level::Info, "event", Fields::new()).unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap()
    }
    assert_eq!(m.records().len(), 200);
}

#[test]
fn time_bounds_and_sink_floor() {
    struct OnlyError;
    impl Sink for OnlyError {
        fn enabled(&self, l: Level) -> bool {
            l == Level::Error
        }
        fn write(&self, _: Record) -> Result<(), SinkError> {
            Ok(())
        }
        fn flush(&self) -> Result<(), SinkError> {
            Ok(())
        }
    }
    let log = Logger::new(
        || panic!("sink floor clock"),
        Arc::new(OnlyError),
        "app".into(),
        Level::Debug,
    )
    .unwrap();
    log.log(Level::Info, "filtered", Fields::new()).unwrap();
    let m = Arc::new(Memory::default());
    let log = Logger::new(
        || UNIX_EPOCH + Duration::from_nanos(7999999),
        m.clone(),
        "app".into(),
        Level::Info,
    )
    .unwrap();
    log.log(Level::Info, "time", Fields::new()).unwrap();
    assert_eq!(m.records()[0].timestamp_ms, 7);
    let bad = Logger::new(
        || UNIX_EPOCH + Duration::from_millis(1 << 48),
        m.clone(),
        "app".into(),
        Level::Info,
    )
    .unwrap();
    assert!(bad.log(Level::Info, "bad", Fields::new()).is_err());
    assert_eq!(m.records().len(), 1);
}
#[test]
fn provenance_optional_fields() {
    use crate::shared::{
        id::{Id, Sequence},
        provenance as p,
    };
    let i = Id::parse("01900000-0000-7000-8000-000000000001").unwrap();
    let j = Id::parse("01900000-0000-7000-8000-000000000002").unwrap();
    let mut ids = Sequence::new(&[i, j]);
    let mut f = p::Factory::new(|| UNIX_EPOCH, || ids.new_id());
    let a = p::Attribution::new(p::AttributionSpec {
        initiator: Some(p::Actor::new(p::ActorKind::User, "alice".into()).unwrap()),
        on_behalf_of: Some(p::Actor::new(p::ActorKind::User, "bob".into()).unwrap()),
        tenant: Some("local".into()),
    })
    .unwrap();
    let scope = f
        .open(p::RootSpec {
            work_id: None,
            origin: p::Origin::Request,
            operation: p::Operation::new("app.run".into()).unwrap(),
            attribution: a,
            executor: p::Actor::new(p::ActorKind::System, "desktop".into()).unwrap(),
        })
        .unwrap();
    let scope = f
        .retry(
            &scope,
            p::Actor::new(p::ActorKind::Service, "worker".into()).unwrap(),
        )
        .unwrap();
    let mut snap = scope.snapshot();
    snap.work.depth = None;
    snap.work.origin = None;
    snap.work.correlation_source = p::CorrelationSource::External;
    snap.work.causation = Some(p::Reference::new(p::ReferenceKind::Event, i).unwrap());
    let scope = p::restore_scope(snap).unwrap();
    let m = Arc::new(Memory::default());
    log_for(m.clone())
        .with_scope(&scope)
        .log(Level::Info, "event", Fields::new())
        .unwrap();
    let s = &m.records()[0].scope;
    for (k, v) in [
        ("previous_attempt", i.to_string()),
        ("cause_kind", "event".into()),
        ("cause_id", i.to_string()),
        ("initiator_id", "alice".into()),
        ("on_behalf_of_id", "bob".into()),
        ("tenant", "local".into()),
        ("executor_id", "worker".into()),
        ("correlation_source", "external".into()),
    ] {
        assert_eq!(s[k], Value::Text(v));
    }
    assert_eq!(s["attempt"], Value::Int(2));
    assert!(!s.contains_key("depth"));
    assert!(!s.contains_key("origin"));
}
