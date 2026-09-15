use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::Store;
use crate::domains::workspace::app::{command, query};
use crate::domains::workspace::domain::{Expected, ListFilter, Status};
use crate::domains::workspace::infra::contract;
use crate::shared::errors::{Classified, Kind};
use crate::shared::id::Id;

const FIRST: &str = "01900000-0000-7000-8000-000000000001";
const SECOND: &str = "01900000-0000-7000-8000-000000000002";

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let mut suffix = [0u8; 8];
        getrandom::fill(&mut suffix).unwrap();
        let hex: String = suffix.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = std::env::temp_dir().join(format!("atelier-workspace-{label}-{hex}"));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self, number: usize) -> PathBuf {
        self.0.join(format!("{number}.json"))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn factory(root: &TempDir) -> impl Fn() -> Store + '_ {
    let counter = Cell::new(0usize);
    move || {
        let number = counter.get();
        counter.set(number + 1);
        Store::open(&root.file(number)).unwrap()
    }
}

fn id(value: &str) -> Id {
    Id::parse(value).unwrap()
}

fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}

fn at(milliseconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(milliseconds)
}

#[test]
fn wp01_persistent_adapter_reruns_workspace_contract() {
    let root01 = TempDir::new("contract-01");
    contract::wm01_fresh(factory(&root01));
    let root02 = TempDir::new("contract-02");
    contract::wm02_register_read_list(factory(&root02));
    let root03 = TempDir::new("contract-03");
    contract::wm03_location_uniqueness_and_restore_collision(factory(&root03));
    let root04 = TempDir::new("contract-04");
    contract::wm04_lifecycle_and_revision_conflict(factory(&root04));
    let root05 = TempDir::new("contract-05");
    contract::wm05_absence_and_invalid_input(factory(&root05));
    let root06 = TempDir::new("contract-06");
    contract::wm06_deterministic_order_and_filters(factory(&root06));
    let root07 = TempDir::new("contract-07");
    contract::wm07_independent_instances(factory(&root07));
    let root08 = TempDir::new("contract-08");
    contract::wm08_output_isolation(factory(&root08));
    let root09 = TempDir::new("contract-09");
    contract::wm09_concurrent_registers(factory(&root09));
    let root10 = TempDir::new("contract-10");
    contract::wm10_concurrent_conditional_renames(factory(&root10));
}

#[test]
fn wp02_state_survives_reopen() {
    let root = TempDir::new("restart");
    let path = root.file(0);
    let store = Store::open(&path).unwrap();
    let workspace = id(FIRST);
    command::Store::register(&store, workspace, "Atelier", "/tmp/atelier", at(100)).unwrap();
    command::Store::rename(&store, workspace, "North", revision(1), at(200)).unwrap();
    command::Store::archive(&store, workspace, revision(2), at(300)).unwrap();
    let expected = query::Store::read(&store, workspace).unwrap().unwrap();
    assert_eq!(expected.status(), Status::Archived);
    drop(store);

    let reopened = Store::open(&path).unwrap();
    assert_eq!(
        query::Store::read(&reopened, workspace).unwrap(),
        Some(expected)
    );
    command::Store::restore(&reopened, workspace, revision(3), at(400)).unwrap();
    assert_eq!(
        query::Store::read(&reopened, workspace)
            .unwrap()
            .unwrap()
            .revision(),
        4
    );
}

#[test]
fn wp03_absent_file_is_empty_until_first_commit() {
    let root = TempDir::new("absent");
    let path = root.file(0);
    let store = Store::open(&path).unwrap();
    assert!(query::Store::read(&store, id(FIRST)).unwrap().is_none());
    assert!(query::Store::list(&store, ListFilter::All)
        .unwrap()
        .is_empty());
    assert!(!path.exists());
    command::Store::register(&store, id(FIRST), "Atelier", "/tmp/atelier", at(100)).unwrap();
    assert!(path.exists());
}

#[test]
fn wp04_corrupt_documents_refuse_open_without_rewrite() {
    let root = TempDir::new("corrupt");
    let valid = |records: &str| format!(r#"{{"format":1,"workspaces":[{records}]}}"#);
    let cases: Vec<(String, &str)> = vec![
        ("{".into(), "workspace.storage_corrupt"),
        (
            r#"{"format":2,"workspaces":[]}"#.into(),
            "workspace.storage_unsupported",
        ),
        (
            r#"{"format":1,"workspaces":[],"extra":true}"#.into(),
            "workspace.storage_corrupt",
        ),
        (
            valid(
                r#"{"id":"01900000-0000-7000-8000-000000000001","name":"Atelier","location":"/tmp/atelier","status":"active","revision":"0","created_at":"100","updated_at":"100"}"#,
            ),
            "workspace.storage_corrupt",
        ),
        (
            valid(
                r#"{"id":"01900000-0000-7000-8000-000000000001","name":"Atelier","location":"/tmp/atelier","status":"active","revision":"1","created_at":"bad","updated_at":"100"}"#,
            ),
            "workspace.storage_corrupt",
        ),
        (
            valid(
                r#"{"id":"01900000-0000-7000-8000-000000000001","name":"Atelier","location":"/tmp/shared","status":"active","revision":"1","created_at":"100","updated_at":"100"},{"id":"01900000-0000-7000-8000-000000000002","name":"Two","location":"/tmp/shared","status":"active","revision":"1","created_at":"100","updated_at":"100"}"#,
            ),
            "workspace.storage_corrupt",
        ),
        (
            r#"{"format":1,"workspaces":[]}{}"#.into(),
            "workspace.storage_corrupt",
        ),
    ];
    for (number, (content, expected_type)) in cases.iter().enumerate() {
        let path = root.file(number);
        fs::write(&path, content).unwrap();
        let error = Store::open(&path).err().expect("document must refuse open");
        let classification = error.classification().unwrap();
        assert_eq!(classification.kind, Kind::Unavailable);
        assert_eq!(classification.error_type, Some(*expected_type));
        assert_eq!(
            error.details().get("path"),
            Some(&path.display().to_string())
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), *content);
    }
}

#[test]
#[cfg(unix)]
fn wp05_failed_write_does_not_change_state() {
    use std::os::unix::fs::PermissionsExt;

    let root = TempDir::new("write-failure");
    let path = root.file(0);
    let parent = path.parent().unwrap();
    let store = Store::open(&path).unwrap();
    command::Store::register(&store, id(FIRST), "Atelier", "/tmp/atelier", at(100)).unwrap();
    let before = fs::read(&path).unwrap();
    fs::set_permissions(parent, fs::Permissions::from_mode(0o500)).unwrap();
    let error =
        command::Store::rename(&store, id(FIRST), "North", revision(1), at(200)).unwrap_err();
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.storage_unavailable")
    );
    assert_eq!(
        query::Store::read(&store, id(FIRST))
            .unwrap()
            .unwrap()
            .revision(),
        1
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::set_permissions(parent, fs::Permissions::from_mode(0o700)).unwrap();
    command::Store::rename(&store, id(FIRST), "North", revision(1), at(200)).unwrap();
}

#[test]
fn wp06_equivalent_state_has_deterministic_bytes() {
    let root = TempDir::new("bytes");
    let first_path = root.file(0);
    let second_path = root.file(1);
    let first = Store::open(&first_path).unwrap();
    let second = Store::open(&second_path).unwrap();
    command::Store::register(&first, id(SECOND), "Two", "/tmp/two", at(100)).unwrap();
    command::Store::register(&first, id(FIRST), "One", "/tmp/one", at(100)).unwrap();
    command::Store::register(&second, id(FIRST), "One", "/tmp/one", at(100)).unwrap();
    command::Store::register(&second, id(SECOND), "Two", "/tmp/two", at(100)).unwrap();
    assert_eq!(
        fs::read(&first_path).unwrap(),
        fs::read(&second_path).unwrap()
    );
    assert!(fs::read_to_string(&first_path).unwrap().contains(FIRST));
}
