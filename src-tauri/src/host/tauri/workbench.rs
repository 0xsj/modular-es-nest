//! Tauri-bound file document facade for workbench restoration.
//!
//! The native side owns the config-directory path and delegates whole-file
//! replacement to the shared fileio leaf. JSON validation stays in the
//! frontend model, so malformed JSON is reported as an invalid snapshot while
//! filesystem failures remain unavailable port failures.

use std::path::PathBuf;

use crate::shared::errors::{Failure, Kind};
use crate::shared::fileio;

pub(crate) struct Workbench {
    path: PathBuf,
}

impl Workbench {
    pub(crate) fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub(crate) fn load(&self) -> Result<Option<String>, Failure> {
        let Some(data) = fileio::read(&self.path)? else {
            return Ok(None);
        };
        String::from_utf8(data).map(Some).map_err(|err| {
            Failure::new(Kind::Unavailable, "workbench snapshot could not be read")
                .with_type("workbench.snapshot_read_failed")
                .with_detail("path", self.path.display().to_string())
                .with_source(err)
        })
    }

    pub(crate) fn save(&self, document: &str) -> Result<(), Failure> {
        fileio::replace(&self.path, document.as_bytes())
    }
}

fn unavailable<T>(result: Result<T, Failure>) -> Result<T, String> {
    result.map_err(|_| "workbench snapshot unavailable".to_owned())
}

#[tauri::command]
pub(crate) fn workbench_snapshot_load(
    state: tauri::State<'_, Workbench>,
) -> Result<Option<String>, String> {
    unavailable(state.load())
}

#[tauri::command]
pub(crate) fn workbench_snapshot_save(
    state: tauri::State<'_, Workbench>,
    document: String,
) -> Result<(), String> {
    unavailable(state.save(&document))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::Workbench;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let mut suffix = [0u8; 8];
            getrandom::fill(&mut suffix).unwrap();
            let hex: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
            Self(std::env::temp_dir().join(format!("atelier-workbench-{label}-{hex}")))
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

    #[test]
    fn missing_snapshot_is_empty_and_save_round_trips() {
        let dir = TempDir::new("round-trip");
        fs::create_dir_all(dir.path()).unwrap();
        let facade = Workbench::new(dir.path().join("workbench.json"));
        assert_eq!(facade.load().unwrap(), None);
        facade.save(r#"{"version":1}"#).unwrap();
        assert_eq!(facade.load().unwrap().as_deref(), Some(r#"{"version":1}"#));
    }

    #[test]
    fn save_replaces_the_previous_document_atomically() {
        let dir = TempDir::new("replace");
        fs::create_dir_all(dir.path()).unwrap();
        let facade = Workbench::new(dir.path().join("workbench.json"));
        facade.save("first").unwrap();
        facade.save("second").unwrap();
        assert_eq!(facade.load().unwrap().as_deref(), Some("second"));
        let temporary = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"));
        assert!(!temporary);
    }
}
