use std::cell::Cell;
use std::error::Error as _;
use std::fs;
use std::path::{Path, PathBuf};

use super::Store;
use crate::domains::preferences::app::{command::Store as _, query::Store as _};
use crate::domains::preferences::domain::{Expected, Key, Scope, Value};
use crate::domains::preferences::infra::contract;
use crate::shared::errors::{Classified, Failure, Kind};
use crate::shared::id::Id;

const FIRST_WORKSPACE: &str = "01900000-0000-7000-8000-000000000001";
const SECOND_WORKSPACE: &str = "01900000-0000-7000-8000-000000000002";

/// A fresh directory under the system temporary directory, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let mut suffix = [0u8; 8];
        getrandom::fill(&mut suffix).unwrap();
        let hex: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
        let path = std::env::temp_dir().join(format!("atelier-persistence-{label}-{hex}"));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// A numbered subdirectory holding one store's document path.
    fn store_path(&self, n: usize) -> PathBuf {
        let dir = self.0.join(n.to_string());
        fs::create_dir_all(&dir).unwrap();
        dir.join("preferences.json")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(entries) = fs::read_dir(&self.0) {
                for entry in entries.flatten() {
                    let _ = fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o700));
                }
            }
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A factory handing each call a store over a fresh path.
fn factory(root: &TempDir) -> impl Fn() -> Store + '_ {
    let counter = Cell::new(0usize);
    move || {
        let n = counter.get();
        counter.set(n + 1);
        Store::open(&root.store_path(n)).unwrap()
    }
}

fn key(text: &str) -> Key {
    Key::new(text).unwrap()
}

fn text(value: &str) -> Value {
    Value::text(value).unwrap()
}

fn workspace(value: &str) -> Scope {
    Scope::for_workspace(Id::parse(value).unwrap())
}

fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}

fn create(store: &Store, scope: Scope, key: &Key, value: Value) {
    store
        .replace(scope, key, value, Expected::absent())
        .unwrap_or_else(|err| panic!("create {key}: {err}"));
}

fn require_failure(err: &Failure, error_type: &str, path: &Path) {
    let classification = err.classification().expect("classified");
    assert_eq!(classification.kind, Kind::Unavailable, "{err}");
    assert_eq!(classification.error_type, Some(error_type), "{err}");
    let message = err.to_string();
    assert!(!message.contains(&path.display().to_string()) && !message.contains("editor"));
    assert_eq!(
        err.details().get("path").map(String::as_str),
        Some(path.display().to_string().as_str())
    );
    match error_type {
        "preferences.storage_corrupt" => assert!(err.details().contains_key("reason")),
        "preferences.storage_unavailable" => assert!(err.source().is_some()),
        _ => {}
    }
}

#[test]
fn s01_contract_m01_to_m10_and_m12() {
    let root = TempDir::new("s01");
    let open = factory(&root);
    contract::m01_fresh_is_empty(&open);
    contract::m02_create_then_read(&open);
    contract::m03_duplicate_create_and_equal_replace(&open);
    contract::m04_revision_conflicts(&open);
    contract::m05_replacement(&open);
    contract::m06_remove_then_recreate(&open);
    contract::m07_deterministic_ordering(&open);
    contract::m08_scope_isolation(&open);
    contract::m09_independent_instances(&open);
    contract::m10_output_isolation(&open);
    contract::m12_fault_wrappers(&open);
}

#[test]
fn s01_contract_m11_concurrency() {
    let root = TempDir::new("s01c");
    contract::m11_concurrent_conditional_writes(factory(&root));
}

#[test]
fn s02_restart() {
    let root = TempDir::new("s02");
    let path = root.store_path(0);
    let store = Store::open(&path).unwrap();
    let scopes = [
        Scope::global(),
        workspace(FIRST_WORKSPACE),
        workspace(SECOND_WORKSPACE),
    ];
    let values = [
        ("text", text("dark")),
        ("empty", text("")),
        ("flag", Value::boolean(true)),
        ("min", Value::integer(i64::MIN)),
        ("max", Value::integer(i64::MAX)),
    ];
    for scope in scopes {
        for (name, value) in &values {
            create(&store, scope, &key(name), value.clone());
        }
    }
    store
        .replace(
            workspace(FIRST_WORKSPACE),
            &key("text"),
            text("light"),
            revision(1),
        )
        .unwrap();
    let before: Vec<_> = scopes.iter().map(|s| store.list(*s).unwrap()).collect();
    drop(store);

    let reopened = Store::open(&path).unwrap();
    for (scope, expected) in scopes.iter().zip(before) {
        assert_eq!(reopened.list(*scope).unwrap(), expected);
    }
    let entry = reopened
        .read(workspace(FIRST_WORKSPACE), &key("text"))
        .unwrap()
        .unwrap();
    assert_eq!(entry.revision(), 2);
    assert_eq!(entry.value(), &text("light"));
    reopened
        .replace(
            workspace(FIRST_WORKSPACE),
            &key("text"),
            text("dim"),
            revision(2),
        )
        .unwrap();
}

#[test]
fn s03_absent_file() {
    let root = TempDir::new("s03");
    let path = root.store_path(0);
    let store = Store::open(&path).unwrap();
    let key = key("editor.theme");
    assert!(store.read(Scope::global(), &key).unwrap().is_none());
    assert!(store.list(Scope::global()).unwrap().is_empty());
    assert!(store
        .replace(Scope::global(), &key, text("dark"), revision(3))
        .is_err());
    store
        .remove(Scope::global(), &key, Expected::absent())
        .unwrap();
    assert!(!path.exists(), "file exists before the first change");
    create(&store, Scope::global(), &key, text("dark"));
    assert!(path.exists(), "file missing after the first change");
}

#[test]
fn s04_corrupt_documents() {
    let root = TempDir::new("s04");
    let valid = |entry: &str| format!(r#"{{"format":1,"entries":[{entry}]}}"#);
    let cases = [
        ("{", "preferences.storage_corrupt"),
        (
            r#"{"format":2,"entries":[]}"#,
            "preferences.storage_unsupported",
        ),
        (
            r#"{"format":1,"entries":[],"extra":true}"#,
            "preferences.storage_corrupt",
        ),
        (
            &valid(
                r#"{"scope":{"kind":"global"},"key":"Bad","value":{"kind":"text","text":"x"},"revision":"1"}"#,
            ),
            "preferences.storage_corrupt",
        ),
        (
            &valid(
                r#"{"scope":{"kind":"global"},"key":"a","value":{"kind":"text","text":"x"},"revision":"0"}"#,
            ),
            "preferences.storage_corrupt",
        ),
        (
            &valid(
                r#"{"scope":{"kind":"global"},"key":"a","value":{"kind":"text","text":"x"},"revision":"1"},{"scope":{"kind":"global"},"key":"a","value":{"kind":"text","text":"y"},"revision":"1"}"#,
            ),
            "preferences.storage_corrupt",
        ),
        (
            &valid(
                r#"{"scope":{"kind":"global"},"key":"a","value":{"kind":"int","int":"x"},"revision":"1"}"#,
            ),
            "preferences.storage_corrupt",
        ),
        (
            r#"{"format":1,"entries":[]}{}"#,
            "preferences.storage_corrupt",
        ),
    ];
    for (n, (content, error_type)) in cases.iter().enumerate() {
        let path = root.store_path(n);
        fs::write(&path, content).unwrap();
        let err = Store::open(&path)
            .err()
            .expect("corrupt document must not open");
        require_failure(&err, error_type, &path);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            *content,
            "file changed by open"
        );
    }
}

#[test]
#[cfg(unix)]
fn s05_write_failures() {
    use std::os::unix::fs::PermissionsExt;
    let root = TempDir::new("s05");
    let path = root.store_path(0);
    let dir = path.parent().unwrap().to_path_buf();
    let store = Store::open(&path).unwrap();
    let key = key("editor.theme");
    create(&store, Scope::global(), &key, text("dark"));
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
    let err = store
        .replace(Scope::global(), &key, text("light"), revision(1))
        .unwrap_err();
    require_failure(&err, "preferences.storage_unavailable", &path);
    let entry = store.read(Scope::global(), &key).unwrap().unwrap();
    assert_eq!((entry.revision(), entry.value()), (1, &text("dark")));
    let reopened = Store::open(&path).unwrap();
    let entry = reopened.read(Scope::global(), &key).unwrap().unwrap();
    assert_eq!((entry.revision(), entry.value()), (1, &text("dark")));
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    store
        .replace(Scope::global(), &key, text("light"), revision(1))
        .unwrap();

    let missing = root.path().join("nope").join("preferences.json");
    let orphan = Store::open(&missing).unwrap();
    let err = orphan
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap_err();
    require_failure(&err, "preferences.storage_unavailable", &missing);
}

#[test]
fn s06_deterministic_bytes() {
    let root = TempDir::new("s06");
    let (first, second) = (root.store_path(0), root.store_path(1));
    let (a, b) = (Store::open(&first).unwrap(), Store::open(&second).unwrap());
    let ws = workspace(FIRST_WORKSPACE);
    create(&a, Scope::global(), &key("z"), text("z"));
    create(&a, ws, &key("m"), Value::integer(1));
    create(&a, Scope::global(), &key("a"), Value::boolean(true));
    create(&b, Scope::global(), &key("a"), Value::boolean(true));
    create(&b, ws, &key("m"), Value::integer(1));
    create(&b, Scope::global(), &key("z"), text("z"));
    let left = fs::read_to_string(&first).unwrap();
    assert_eq!(left, fs::read_to_string(&second).unwrap());
    let want = format!(
        concat!(
            r#"{{"format":1,"entries":[{{"scope":{{"kind":"global"}},"key":"a","value":{{"kind":"bool","bool":true}},"revision":"1"}},"#,
            r#"{{"scope":{{"kind":"global"}},"key":"z","value":{{"kind":"text","text":"z"}},"revision":"1"}},"#,
            r#"{{"scope":{{"kind":"workspace","workspace_id":"{}"}},"key":"m","value":{{"kind":"int","int":"1"}},"revision":"1"}}]}}"#,
            "\n"
        ),
        FIRST_WORKSPACE
    );
    assert_eq!(left, want);
    assert_eq!(
        Store::open(&first)
            .unwrap()
            .list(Scope::global())
            .unwrap()
            .len(),
        2
    );
}
