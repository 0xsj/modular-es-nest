//! Plain-data desktop wire boundary for Workspace metadata and lifecycle.
//! Native framework commands live in `host::tauri`; this module is reusable in
//! handler tests and has no framework dependency.
#![doc = include_str!("desktop/CONTRACT.md")]

use serde::{Deserialize, Serialize};

use crate::domains::workspace::app::{command, query};
use crate::domains::workspace::domain;
use crate::shared::errors::{public_info, Classified, Failure as Fault, Kind};
use crate::shared::id::Id;

#[cfg(test)]
mod tests;

pub(crate) const FILTER_ACTIVE: &str = "active";
pub(crate) const FILTER_ALL: &str = "all";
pub(crate) const EXPECTED_ABSENT: &str = "absent";
pub(crate) const EXPECTED_REVISION: &str = "revision";
pub(crate) const STATUS_CHANGED: &str = "changed";
pub(crate) const STATUS_UNCHANGED: &str = "unchanged";
pub(crate) const COMMIT_NONE: &str = "none";
pub(crate) const COMMIT_NOT_APPLIED: &str = "not_applied";
pub(crate) const COMMIT_UNKNOWN: &str = "unknown";

const PROBLEM_MISSING: &str = "missing";
const PROBLEM_UNKNOWN: &str = "unknown";
const PROBLEM_INVALID: &str = "invalid";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Expected {
    pub(crate) kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) revision: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ReadRequest {
    pub(crate) id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ListRequest {
    pub(crate) filter: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RegisterRequest {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) location: String,
    pub(crate) at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RenameRequest {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) expected: Expected,
    pub(crate) at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct LifecycleRequest {
    pub(crate) id: String,
    pub(crate) expected: Expected,
    pub(crate) at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Workspace {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) location: String,
    pub(crate) status: String,
    pub(crate) revision: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Event {
    pub(crate) name: String,
    pub(crate) workspace_id: String,
    pub(crate) revision: String,
    pub(crate) title: String,
    pub(crate) location: String,
    pub(crate) status: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReadResponse {
    pub(crate) found: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) workspace: Option<Workspace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ListResponse {
    pub(crate) workspaces: Vec<Workspace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RegisteredResponse {
    pub(crate) workspace: Workspace,
    pub(crate) event: Event,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MutationResponse {
    pub(crate) status: String,
    pub(crate) workspace: Workspace,
    pub(crate) event: Option<Event>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ForgottenResponse {
    pub(crate) revision: String,
    pub(crate) event: Event,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ForgetResponse {
    pub(crate) found: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) workspace: Option<ForgottenResponse>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Failure {
    pub(crate) kind: String,
    pub(crate) message: String,
    #[serde(rename = "type")]
    pub(crate) error_type: Option<String>,
    pub(crate) fields: std::collections::BTreeMap<String, String>,
    pub(crate) commit: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outcome<T> {
    pub(crate) ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) value: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) failure: Option<Failure>,
}

impl<T> Outcome<T> {
    fn succeeded(value: T) -> Self {
        Self {
            ok: true,
            value: Some(value),
            failure: None,
        }
    }
    fn failed(failure: Failure) -> Self {
        Self {
            ok: false,
            value: None,
            failure: Some(failure),
        }
    }
}

pub(crate) struct Handler<S, P, Q> {
    commands: command::Service<S, P>,
    queries: query::Service<Q>,
}

impl<S: command::Store, P: command::Publisher, Q: query::Store> Handler<S, P, Q> {
    pub(crate) fn new(commands: command::Service<S, P>, queries: query::Service<Q>) -> Self {
        Self { commands, queries }
    }

    pub(crate) fn read(&self, request: &ReadRequest) -> Outcome<ReadResponse> {
        let id = match decode_id("id", &request.id) {
            Ok(id) => id,
            Err(err) => return Outcome::failed(encode_failure(&err, false)),
        };
        match self.queries.read(id) {
            Ok(workspace) => Outcome::succeeded(ReadResponse {
                found: workspace.is_some(),
                workspace: workspace.as_ref().map(encode_workspace),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, false)),
        }
    }

    pub(crate) fn list(&self, request: &ListRequest) -> Outcome<ListResponse> {
        let filter = match decode_filter("filter", &request.filter) {
            Ok(filter) => filter,
            Err(err) => return Outcome::failed(encode_failure(&err, false)),
        };
        match self.queries.list(filter) {
            Ok(workspaces) => Outcome::succeeded(ListResponse {
                workspaces: workspaces.iter().map(encode_workspace).collect(),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, false)),
        }
    }

    pub(crate) fn register(&self, request: &RegisterRequest) -> Outcome<RegisteredResponse> {
        let decoded = decode_id("id", &request.id)
            .and_then(|id| decode_time("at", &request.at).map(|at| (id, at)));
        let (id, at) = match decoded {
            Ok(value) => value,
            Err(err) => return Outcome::failed(encode_failure(&err, true)),
        };
        match self
            .commands
            .register(id, &request.name, &request.location, at)
        {
            Ok(result) => Outcome::succeeded(RegisteredResponse {
                workspace: encode_workspace(&result.workspace),
                event: encode_event(&result.event),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, true)),
        }
    }

    pub(crate) fn rename(&self, request: &RenameRequest) -> Outcome<MutationResponse> {
        let decoded = decode_id("id", &request.id)
            .and_then(|id| {
                decode_expected("expected", &request.expected).map(|expected| (id, expected))
            })
            .and_then(|(id, expected)| decode_time("at", &request.at).map(|at| (id, expected, at)));
        let (id, expected, at) = match decoded {
            Ok(value) => value,
            Err(err) => return Outcome::failed(encode_failure(&err, true)),
        };
        match self.commands.rename(id, &request.name, expected, at) {
            Ok(result) => Outcome::succeeded(encode_mutation(&result)),
            Err(err) => Outcome::failed(encode_failure(&err, true)),
        }
    }

    pub(crate) fn archive(&self, request: &LifecycleRequest) -> Outcome<MutationResponse> {
        self.lifecycle(request, |commands, id, expected, at| {
            commands.archive(id, expected, at)
        })
    }

    pub(crate) fn restore(&self, request: &LifecycleRequest) -> Outcome<MutationResponse> {
        self.lifecycle(request, |commands, id, expected, at| {
            commands.restore(id, expected, at)
        })
    }

    fn lifecycle<F>(&self, request: &LifecycleRequest, call: F) -> Outcome<MutationResponse>
    where
        F: FnOnce(
            &command::Service<S, P>,
            Id,
            domain::Expected,
            std::time::SystemTime,
        ) -> Result<domain::MutationOutcome, command::Error>,
    {
        let decoded = decode_id("id", &request.id)
            .and_then(|id| {
                decode_expected("expected", &request.expected).map(|expected| (id, expected))
            })
            .and_then(|(id, expected)| {
                request
                    .at
                    .as_deref()
                    .ok_or_else(|| invalid_request("at", PROBLEM_MISSING))
                    .and_then(|at| decode_time("at", at).map(|at| (id, expected, at)))
            });
        let (id, expected, at) = match decoded {
            Ok(value) => value,
            Err(err) => return Outcome::failed(encode_failure(&err, true)),
        };
        match call(&self.commands, id, expected, at) {
            Ok(result) => Outcome::succeeded(encode_mutation(&result)),
            Err(err) => Outcome::failed(encode_failure(&err, true)),
        }
    }

    pub(crate) fn forget(&self, request: &LifecycleRequest) -> Outcome<ForgetResponse> {
        let decoded = decode_id("id", &request.id).and_then(|id| {
            decode_expected("expected", &request.expected).map(|expected| (id, expected))
        });
        let (id, expected) = match decoded {
            Ok(value) => value,
            Err(err) => return Outcome::failed(encode_failure(&err, true)),
        };
        match self.commands.forget(id, expected) {
            Ok(result) => Outcome::succeeded(ForgetResponse {
                found: result.is_some(),
                workspace: result.as_ref().map(|forgotten| ForgottenResponse {
                    revision: forgotten.revision.to_string(),
                    event: encode_event(&forgotten.event),
                }),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, true)),
        }
    }
}

impl<S: command::Store, P: command::Publisher, Q: query::Store> Handler<S, P, Q> {
    pub(crate) fn read_document(&self, document: &str) -> Outcome<ReadResponse> {
        match decode_document(document) {
            Some(request) => self.read(&request),
            None => Outcome::failed(invalid_document(false)),
        }
    }
    pub(crate) fn list_document(&self, document: &str) -> Outcome<ListResponse> {
        match decode_document(document) {
            Some(request) => self.list(&request),
            None => Outcome::failed(invalid_document(false)),
        }
    }
    pub(crate) fn register_document(&self, document: &str) -> Outcome<RegisteredResponse> {
        match decode_document(document) {
            Some(request) => self.register(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }
    pub(crate) fn rename_document(&self, document: &str) -> Outcome<MutationResponse> {
        match decode_document(document) {
            Some(request) => self.rename(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }
    pub(crate) fn archive_document(&self, document: &str) -> Outcome<MutationResponse> {
        match decode_document(document) {
            Some(request) => self.archive(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }
    pub(crate) fn restore_document(&self, document: &str) -> Outcome<MutationResponse> {
        match decode_document(document) {
            Some(request) => self.restore(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }
    pub(crate) fn forget_document(&self, document: &str) -> Outcome<ForgetResponse> {
        match decode_document(document) {
            Some(request) => self.forget(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }
}

fn decode_document<T: serde::de::DeserializeOwned>(document: &str) -> Option<T> {
    let value: serde_json::Value = serde_json::from_str(document).ok()?;
    if !value.is_object() {
        return None;
    }
    serde_json::from_value(value).ok()
}

fn invalid_document(write: bool) -> Failure {
    encode_failure(&invalid_request("request", PROBLEM_INVALID), write)
}

fn invalid_request(path: impl Into<String>, problem: &str) -> Fault {
    Fault::new(Kind::Invalid, "invalid request")
        .with_type("desktop.invalid_request")
        .with_field(path, problem)
}

fn decode_id(path: &str, value: &str) -> Result<Id, Fault> {
    if value.is_empty() {
        return Err(invalid_request(path, PROBLEM_MISSING));
    }
    Id::parse(value).map_err(|_| invalid_request(path, PROBLEM_INVALID))
}

fn decode_filter(path: &str, value: &str) -> Result<domain::ListFilter, Fault> {
    match value {
        FILTER_ACTIVE => Ok(domain::ListFilter::ActiveOnly),
        FILTER_ALL => Ok(domain::ListFilter::All),
        "" => Err(invalid_request(path, PROBLEM_MISSING)),
        _ => Err(invalid_request(path, PROBLEM_UNKNOWN)),
    }
}

fn decode_expected(path: &str, value: &Expected) -> Result<domain::Expected, Fault> {
    match value.kind.as_str() {
        EXPECTED_ABSENT => Ok(domain::Expected::absent()),
        EXPECTED_REVISION => match value.revision.as_deref().and_then(parse_revision) {
            Some(revision) => domain::Expected::revision(revision),
            None => Err(invalid_request(format!("{path}.revision"), PROBLEM_INVALID)),
        },
        "" => Err(invalid_request(format!("{path}.kind"), PROBLEM_MISSING)),
        _ => Err(invalid_request(format!("{path}.kind"), PROBLEM_UNKNOWN)),
    }
}

fn parse_revision(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|revision: &u64| *revision > 0)
}

fn decode_time(path: &str, value: &str) -> Result<std::time::SystemTime, Fault> {
    parse_rfc3339_millis(value).ok_or_else(|| invalid_request(path, PROBLEM_INVALID))
}

fn encode_workspace(workspace: &domain::Workspace) -> Workspace {
    Workspace {
        id: workspace.id().to_string(),
        name: workspace.name().to_owned(),
        location: workspace.location().to_owned(),
        status: workspace.status().as_str().to_owned(),
        revision: workspace.revision().to_string(),
        created_at: format_rfc3339_millis(workspace.created_at()),
        updated_at: format_rfc3339_millis(workspace.updated_at()),
    }
}

fn encode_event(event: &domain::Event) -> Event {
    Event {
        name: event.name.to_owned(),
        workspace_id: event.workspace.to_string(),
        revision: event.revision.to_string(),
        title: event.title.to_owned(),
        location: event.location.to_owned(),
        status: event.status.as_str().to_owned(),
    }
}

fn encode_mutation(result: &domain::MutationOutcome) -> MutationResponse {
    MutationResponse {
        status: if result.is_changed() {
            STATUS_CHANGED
        } else {
            STATUS_UNCHANGED
        }
        .to_owned(),
        workspace: encode_workspace(result.workspace()),
        event: result.event().map(encode_event),
    }
}

fn encode_failure(err: &dyn Classified, write: bool) -> Failure {
    let view = public_info(err.classification());
    let commit = if !write {
        COMMIT_NONE
    } else if matches!(view.kind, Kind::Invalid | Kind::Conflict) {
        COMMIT_NOT_APPLIED
    } else {
        COMMIT_UNKNOWN
    };
    Failure {
        kind: view.kind.as_str().to_owned(),
        message: view.message,
        error_type: view.error_type,
        fields: view.fields,
        commit: commit.to_owned(),
    }
}

fn parse_rfc3339_millis(value: &str) -> Option<std::time::SystemTime> {
    let bytes = value.as_bytes();
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year = number(&bytes[0..4])? as i32;
    let month = number(&bytes[5..7])?;
    let day = number(&bytes[8..10])?;
    let hour = number(&bytes[11..13])?;
    let minute = number(&bytes[14..16])?;
    let second = number(&bytes[17..19])?;
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let mut index = 19;
    let mut millis = 0u32;
    if bytes.get(index) == Some(&b'.') {
        index += 1;
        let start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        if start == index || index - start > 9 {
            return None;
        }
        let mut fraction = number(&bytes[start..index])?;
        let digits = index - start;
        if digits < 3 {
            fraction *= 10u32.pow((3 - digits) as u32);
        }
        millis = fraction % 1000;
    }
    if bytes.get(index) != Some(&b'Z') || index + 1 != bytes.len() {
        return None;
    }
    let days = days_from_civil(year, month, day);
    let total = days
        .checked_mul(86_400_000)?
        .checked_add(i64::from(hour) * 3_600_000)?
        .checked_add(i64::from(minute) * 60_000)?
        .checked_add(i64::from(second) * 1_000)?
        .checked_add(i64::from(millis))?;
    std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_millis(total as u64))
}

fn format_rfc3339_millis(value: std::time::SystemTime) -> String {
    let millis = value
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let days = millis.div_euclid(86_400_000);
    let day_millis = millis.rem_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        day_millis / 3_600_000,
        day_millis / 60_000 % 60,
        day_millis / 1_000 % 60,
        day_millis % 1000
    )
}

fn number(value: &[u8]) -> Option<u32> {
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return None;
    }
    value.iter().try_fold(0u32, |total, byte| {
        total.checked_mul(10)?.checked_add(u32::from(byte - b'0'))
    })
}
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = (if year >= 0 { year } else { year - 399 }).div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era - 719468
}
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719468;
    let era = (if days >= 0 { days } else { days - 146096 }).div_euclid(146097);
    let day_of_era = days - era * 146097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096).div_euclid(365);
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2).div_euclid(153);
    let day = day_of_year - (153 * month_part + 2).div_euclid(5) + 1;
    let month = month_part + if month_part < 10 { 3 } else { -9 };
    (year + i64::from(month <= 2), month, day)
}
