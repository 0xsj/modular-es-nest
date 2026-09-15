//! Composition of the preferences slice. The file-backed adapter is
//! selected explicitly as the default store; a document that cannot be read
//! refuses startup rather than starting empty. The memory adapter remains
//! for tests and a deliberate ephemeral mode. One store instance serves both
//! ports; the publisher is Discard until a subscriber exists.
use std::path::Path;
use std::sync::Arc;

use crate::domains::preferences::app::{command, query};
use crate::domains::preferences::infra::persistence::Store;
use crate::domains::preferences::transport::desktop::Handler;
use crate::domains::workspace::app::{command as workspace_command, query as workspace_query};
use crate::domains::workspace::infra::persistence as workspace_persistence;
use crate::domains::workspace::transport::desktop::Handler as WorkspaceHandler;
use crate::host::tauri::{
    CommandStore, Facades, Preferences, QueryStore, Workbench, Workspace, WorkspaceCommandStore,
    WorkspaceQueryStore,
};
use crate::shared::errors::Failure;
use crate::shared::fileio;

const DOCUMENT: &str = "preferences.json";
const WORKBENCH_DOCUMENT: &str = "workbench.json";
const WORKSPACE_DOCUMENT: &str = "workspace.json";

pub(super) fn compose(config_dir: &Path) -> Result<Facades, Failure> {
    fileio::ensure_dir(config_dir)?;
    let store = Arc::new(Store::open(&config_dir.join(DOCUMENT))?);
    let commands: CommandStore = Box::new(Arc::clone(&store));
    let queries: QueryStore = Box::new(store);
    let handler = Handler::new(
        command::Service::new(commands, command::Discard),
        query::Service::new(queries),
    );
    let workspace_store = Arc::new(workspace_persistence::Store::open(
        &config_dir.join(WORKSPACE_DOCUMENT),
    )?);
    let workspace_commands: WorkspaceCommandStore = Box::new(Arc::clone(&workspace_store));
    let workspace_queries: WorkspaceQueryStore = Box::new(workspace_store);
    let workspace_handler = WorkspaceHandler::new(
        workspace_command::Service::new(workspace_commands, workspace_command::Discard),
        workspace_query::Service::new(workspace_queries),
    );
    Ok(Facades {
        preferences: Preferences::new(handler),
        workbench: Workbench::new(config_dir.join(WORKBENCH_DOCUMENT)),
        workspace: Workspace::new(workspace_handler),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::compose;
    use crate::shared::errors::Classified;

    const CREATE_DOCUMENT: &str = r#"{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"text","text":"dark"},"expected":{"kind":"absent"}}"#;
    const CREATE_FIXTURE: &str = r#"{"ok":true,"value":{"status":"changed","entry":{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"text","text":"dark"},"revision":"1"},"event":{"name":"preference.changed","scope":{"kind":"global"},"key":"editor.theme","revision":"1","value":{"kind":"text","text":"dark"}}}}"#;
    const READ_DOCUMENT: &str = r#"{"scope":{"kind":"global"},"key":"editor.theme"}"#;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let mut suffix = [0u8; 8];
            getrandom::fill(&mut suffix).unwrap();
            let hex: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
            Self(std::env::temp_dir().join(format!("atelier-root-{label}-{hex}")))
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// N01/N02: the composed facade serves the wire round trip over the
    /// file-backed store root selected, creating the config directory.
    #[test]
    fn composed_preferences_round_trip() {
        let dir = TempDir::new("round-trip");
        let facades = compose(dir.path()).unwrap();
        let facade = &facades.preferences;
        let created = serde_json::to_string(&facade.replace(CREATE_DOCUMENT)).unwrap();
        assert_eq!(created, CREATE_FIXTURE);
        assert!(dir.path().join("preferences.json").exists());
        let entry = facade
            .read(READ_DOCUMENT)
            .value
            .unwrap()
            .entry
            .expect("stored");
        assert_eq!(entry.revision, "1");
        let listed = facade.list(r#"{"scope":{"kind":"global"}}"#);
        assert_eq!(listed.value.unwrap().entries.len(), 1);
        let resolved = facade.resolve(
            r#"{"scope":{"kind":"global"},"key":"editor.wrap","fallback":{"kind":"bool","bool":true}}"#,
        );
        assert!(!resolved.value.unwrap().stored);
        let removed = facade.remove(
            r#"{"scope":{"kind":"global"},"key":"editor.theme","expected":{"kind":"revision","revision":"1"}}"#,
        );
        assert_eq!(removed.value.unwrap().revision.as_deref(), Some("2"));
    }

    /// N03: a document the facade cannot decode is the contract's failure.
    #[test]
    fn composed_preferences_invalid_document() {
        let dir = TempDir::new("invalid");
        let facades = compose(dir.path()).unwrap();
        let write = serde_json::to_string(&facades.preferences.replace("not json")).unwrap();
        assert_eq!(
            write,
            r#"{"ok":false,"failure":{"kind":"invalid","message":"invalid request","type":"desktop.invalid_request","fields":{"request":"invalid"},"commit":"not_applied"}}"#
        );
        assert_eq!(
            facades.preferences.read("not json").failure.unwrap().commit,
            "none"
        );
    }

    /// A completed write survives a recomposition over the same directory.
    #[test]
    fn composed_preferences_survive_restart() {
        let dir = TempDir::new("restart");
        {
            let facades = compose(dir.path()).unwrap();
            assert!(facades.preferences.replace(CREATE_DOCUMENT).ok);
        }
        let again = compose(dir.path()).unwrap();
        let entry = again
            .preferences
            .read(READ_DOCUMENT)
            .value
            .unwrap()
            .entry
            .expect("persisted");
        assert_eq!(entry.revision, "1");
        assert_eq!(entry.value.text.as_deref(), Some("dark"));
    }

    #[test]
    fn composed_workspace_survives_restart() {
        let dir = TempDir::new("workspace-restart");
        let register = r#"{"id":"01900000-0000-7000-8000-000000000001","name":"Atelier","location":"/tmp/atelier","at":"2026-09-15T12:00:00.123Z"}"#;
        let read = r#"{"id":"01900000-0000-7000-8000-000000000001"}"#;
        {
            let facades = compose(dir.path()).unwrap();
            assert!(facades.workspace.register(register).ok);
        }
        assert!(dir.path().join("workspace.json").exists());
        let again = compose(dir.path()).unwrap();
        let outcome = again.workspace.read(read);
        assert!(outcome.ok);
        let value = outcome.value.unwrap();
        assert!(value.found);
        assert_eq!(value.workspace.unwrap().revision, "1");
    }

    /// A corrupt document refuses composition instead of starting empty.
    #[test]
    fn corrupt_document_refuses_composition() {
        let dir = TempDir::new("corrupt");
        fs::create_dir_all(dir.path()).unwrap();
        fs::write(dir.path().join("preferences.json"), "{").unwrap();
        let err = compose(dir.path())
            .err()
            .expect("corrupt document must refuse");
        assert_eq!(
            err.classification().unwrap().error_type,
            Some("preferences.storage_corrupt")
        );
    }

    /// N05: each composition over its own directory owns its own state.
    #[test]
    fn compositions_are_independent() {
        let first = TempDir::new("first");
        let second = TempDir::new("second");
        let a = compose(first.path()).unwrap();
        let b = compose(second.path()).unwrap();
        assert!(a.preferences.replace(CREATE_DOCUMENT).ok);
        assert!(!b.preferences.read(READ_DOCUMENT).value.unwrap().found);
    }
}
