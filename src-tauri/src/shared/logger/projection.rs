use super::*;
use crate::shared::{
    errors::{public_info, Classification, Classified},
    provenance::{ActorKind, CorrelationSource, Origin, ReferenceKind, Scope},
};
#[derive(Clone)]
pub struct ErrorInfo {
    fields: Fields,
    public_fields: Fields,
}
impl ErrorInfo {
    pub fn classified(e: &dyn Classified) -> Self {
        Self::project(e.classification(), e.source().is_some())
    }
    pub fn unknown(e: &dyn Error) -> Self {
        Self::project(None, e.source().is_some())
    }
    fn project(c: Option<Classification<'_>>, has_cause: bool) -> Self {
        let pub_ = public_info(c);
        let mut fields = Fields::from([
            ("classified".into(), Value::Bool(c.is_some())),
            (
                "kind".into(),
                Value::Text(c.map_or(Kind::Internal, |c| c.kind).as_str().into()),
            ),
            ("message".into(), Value::Text(pub_.message)),
            ("has_cause".into(), Value::Bool(has_cause)),
        ]);
        if let Some(t) = pub_.error_type {
            fields.insert("type".into(), Value::Text(t));
        }
        Self {
            fields,
            public_fields: pub_
                .fields
                .into_iter()
                .map(|(k, v)| (k, Value::Text(v)))
                .collect(),
        }
    }
}
fn actor(k: ActorKind) -> &'static str {
    match k {
        ActorKind::Anonymous => "anonymous",
        ActorKind::User => "user",
        ActorKind::Service => "service",
        ActorKind::System => "system",
    }
}
impl Logger {
    pub fn with_error(&self, error: Option<ErrorInfo>) -> Self {
        let mut n = self.clone();
        n.error.clear();
        n.error_fields.clear();
        if let Some(e) = error {
            n.error = e.fields;
            n.error_fields = e.public_fields;
        }
        n
    }
    pub fn with_scope(&self, scope: &Scope) -> Self {
        let s = scope.snapshot();
        let w = s.work;
        let mut f = Fields::new();
        let mut text = |k: &str, v: String| {
            f.insert(k.into(), Value::Text(v));
        };
        text("scope_id", s.scope_id.to_string());
        text("work_id", w.work_id.to_string());
        text("correlation_id", w.correlation_id.to_string());
        text(
            "correlation_source",
            match w.correlation_source {
                CorrelationSource::Local => "local",
                CorrelationSource::External => "external",
            }
            .into(),
        );
        text("operation", w.operation.as_str().into());
        text("executor_kind", actor(s.executor.kind()).into());
        text("executor_id", s.executor.identity().into());
        if let Some(o) = w.origin {
            text(
                "origin",
                match o {
                    Origin::Request => "request",
                    Origin::Schedule => "schedule",
                    Origin::Backfill => "backfill",
                    Origin::Startup => "startup",
                }
                .into(),
            );
        }
        if let Some(c) = w.causation {
            text(
                "cause_kind",
                match c.kind() {
                    ReferenceKind::Scope => "scope",
                    ReferenceKind::Work => "work",
                    ReferenceKind::Event => "event",
                }
                .into(),
            );
            text("cause_id", c.id().to_string());
        }
        if let Some(p) = s.previous_attempt {
            text("previous_attempt", p.to_string());
        }
        let a = w.attribution.snapshot();
        if let Some(a) = a.initiator {
            text("initiator_kind", actor(a.kind()).into());
            text("initiator_id", a.identity().into());
        }
        if let Some(a) = a.on_behalf_of {
            text("on_behalf_of_kind", actor(a.kind()).into());
            text("on_behalf_of_id", a.identity().into());
        }
        if let Some(t) = a.tenant {
            text("tenant", t);
        }
        f.insert("attempt".into(), Value::Int(s.attempt.into()));
        f.insert(
            "started_at_ms".into(),
            Value::Int(
                s.started_at
                    .duration_since(UNIX_EPOCH)
                    .expect("validated scope time")
                    .as_millis() as i64,
            ),
        );
        if let Some(d) = w.depth {
            f.insert("depth".into(), Value::Int(d.into()));
        }
        let mut n = self.clone();
        n.scope = f;
        n
    }
}
