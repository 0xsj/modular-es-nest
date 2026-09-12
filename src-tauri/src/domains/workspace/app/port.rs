use std::time::SystemTime;
use crate::domains::workspace::domain::{Expected, ForgetResult, ListFilter, MutationResult, RegisterResult, Workspace};
use crate::shared::{errors::Failure, id::Id};

pub(crate) trait WorkspaceStore {
    fn register(&self, id: Id, name: &str, location: &str, at: SystemTime) -> Result<RegisterResult, Failure>;
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure>;
    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure>;
    fn rename(&self, id: Id, name: &str, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure>;
    fn archive(&self, id: Id, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure>;
    fn restore(&self, id: Id, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure>;
    fn forget(&self, id: Id, expected: Expected) -> Result<ForgetResult, Failure>;
}
