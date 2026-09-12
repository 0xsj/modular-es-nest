use super::{actor::invalid, Attribution, Operation, Reference, ReferenceKind};
use crate::shared::{errors::Failure, id::Id};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Request,
    Schedule,
    Backfill,
    Startup,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorrelationSource {
    Local,
    External,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkSnapshot {
    pub work_id: Id,
    pub correlation_id: Id,
    pub correlation_source: CorrelationSource,
    pub causation: Option<Reference>,
    pub origin: Option<Origin>,
    pub operation: Operation,
    pub attribution: Attribution,
    pub depth: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkContext {
    pub(super) data: WorkSnapshot,
}
impl WorkContext {
    pub fn snapshot(&self) -> WorkSnapshot {
        self.data.clone()
    }
}
pub(super) fn validate_work(s: &WorkSnapshot, known_work: bool) -> Result<(), Failure> {
    if known_work
        && s.causation
            .is_some_and(|r| r.kind() == ReferenceKind::Work && r.id() == s.work_id)
    {
        return Err(invalid("invalid_work"));
    }
    if let Some(d) = s.depth {
        if (s.correlation_source == CorrelationSource::Local && d == 0 && s.causation.is_some())
            || (d > 0 && s.causation.is_none())
        {
            return Err(invalid("invalid_depth"));
        }
    }
    Ok(())
}
pub fn restore_work(data: WorkSnapshot) -> Result<WorkContext, Failure> {
    validate_work(&data, true)?;
    Ok(WorkContext { data })
}
