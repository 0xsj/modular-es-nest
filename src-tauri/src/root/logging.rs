use crate::shared::{
    clock::{Clock, System},
    id::{Id, V7},
    logger::{Console, Fields, Level, Logger, Sink},
    provenance::{Actor, ActorKind, Attribution, Factory, Operation, Origin, RootSpec},
};
use std::{
    io::{self, Write},
    sync::Arc,
};
fn report(result: Result<(), crate::shared::errors::Failure>) {
    if result.is_err() {
        let _ = writeln!(io::stderr(), "atelier: diagnostic output unavailable");
    }
}
pub(super) fn console_logger() -> Result<Logger, crate::shared::errors::Failure> {
    let mut ids = V7::new(|| System.now());
    bootstrap_logger(
        || System.now(),
        || ids.new_id(),
        Arc::new(Console::new(io::stderr())),
        "atelier-tauri".into(),
    )
}

fn bootstrap_logger<C, G>(
    clock: C,
    generate: G,
    sink: Arc<dyn Sink>,
    service: String,
) -> Result<Logger, crate::shared::errors::Failure>
where
    C: Fn() -> std::time::SystemTime + Clone + Send + Sync + 'static,
    G: FnMut() -> Result<Id, crate::shared::errors::Failure>,
{
    let log = Logger::new(clock.clone(), sink, service.clone(), Level::Info)?;
    let operation = Operation::new("app.startup".into())?;
    let executor = Actor::new(ActorKind::System, service)?;
    let mut factory = Factory::new(clock, generate);
    let scope = factory.open(RootSpec {
        work_id: None,
        origin: Origin::Startup,
        operation,
        attribution: Attribution::default(),
        executor,
    })?;
    Ok(log.with_scope(&scope))
}
pub(super) fn run_logged(log: &Logger, run: impl FnOnce()) {
    report(log.log(Level::Info, "app.starting", Fields::new()));
    run();
    report(log.log(Level::Info, "app.stopped", Fields::new()));
    report(log.flush());
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::{
        clock::{Clock, Fixed},
        errors::Classified,
        id::{Id, Sequence},
        logger::{Memory, Value},
    };
    #[test]
    fn logged_host_runs_once() {
        let m = Arc::new(Memory::default());
        let log = Logger::new(|| System.now(), m.clone(), "test".into(), Level::Info).unwrap();
        let mut calls = 0;
        run_logged(&log, || calls += 1);
        assert_eq!(calls, 1);
        let r = m.records();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].message, "app.starting");
        assert_eq!(r[1].message, "app.stopped");
    }

    #[test]
    fn bootstrap_logger_binds_process_scope() {
        let first = Id::parse("01900000-0000-7000-8000-000000000001").unwrap();
        let mut ids = Sequence::new(&[first]);
        let clock = Arc::new(Fixed::new(
            std::time::UNIX_EPOCH + std::time::Duration::from_millis(42),
        ));
        let memory = Arc::new(Memory::default());
        let log = bootstrap_logger(
            move || clock.now(),
            || ids.new_id(),
            memory.clone(),
            "atelier-test".into(),
        )
        .unwrap();
        log.log(Level::Info, "app.starting", Fields::new()).unwrap();
        let records = memory.records();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].scope["scope_id"], Value::Text(first.to_string()));
        assert_eq!(records[0].scope["work_id"], Value::Text(first.to_string()));
        assert_eq!(
            records[0].scope["correlation_id"],
            Value::Text(first.to_string())
        );
        assert_eq!(
            records[0].scope["operation"],
            Value::Text("app.startup".into())
        );
        assert_eq!(
            records[0].scope["executor_id"],
            Value::Text("atelier-test".into())
        );
        assert_eq!(records[0].scope["started_at_ms"], Value::Int(42));
    }

    #[test]
    fn bootstrap_logger_preserves_id_failure() {
        let clock = Arc::new(Fixed::new(std::time::UNIX_EPOCH));
        let mut ids = Sequence::new(&[]);
        let err = bootstrap_logger(
            move || clock.now(),
            || ids.new_id(),
            Arc::new(Memory::default()),
            "atelier-test".into(),
        )
        .err()
        .expect("empty ID sequence should fail bootstrap");
        assert_eq!(
            err.classification().unwrap().error_type,
            Some("id.sequence_exhausted")
        );
    }
}
#[cfg(test)]
mod failure_tests {
    use super::*;
    use crate::shared::logger::{Record, Sink, SinkError};
    struct Failed;
    impl Sink for Failed {
        fn enabled(&self, _: Level) -> bool {
            true
        }
        fn write(&self, _: Record) -> Result<(), SinkError> {
            Err(Box::new(io::Error::other("private sink failure")))
        }
        fn flush(&self) -> Result<(), SinkError> {
            Err(Box::new(io::Error::other("private flush failure")))
        }
    }
    #[test]
    fn sink_failure_does_not_skip_host() {
        let log = Logger::new(
            || System.now(),
            Arc::new(Failed),
            "test".into(),
            Level::Info,
        )
        .unwrap();
        let mut calls = 0;
        run_logged(&log, || calls += 1);
        assert_eq!(calls, 1);
    }
}
