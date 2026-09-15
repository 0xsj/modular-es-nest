use std::error::Error as _;
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::shared::errors::Classified;

/// A fresh directory under the system temporary directory, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let mut suffix = [0u8; 8];
        getrandom::fill(&mut suffix).unwrap();
        let hex: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
        let path = std::env::temp_dir().join(format!("atelier-fileio-{label}-{hex}"));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
            if let Ok(entries) = fs::read_dir(&self.0) {
                for entry in entries.flatten() {
                    let _ = fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o700));
                }
            }
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn require_failure(err: Failure, error_type: &str, path: &Path) {
    let classification = err.classification().expect("classified");
    assert_eq!(classification.kind, Kind::Unavailable, "{err}");
    assert_eq!(classification.error_type, Some(error_type), "{err}");
    assert_eq!(
        err.details().get("path").map(String::as_str),
        Some(path.display().to_string().as_str())
    );
    assert!(!err.to_string().contains(&path.display().to_string()));
    assert!(err.source().is_some(), "operating system cause missing");
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn f01_read_absent_and_directory() {
    let dir = TempDir::new("f01");
    assert_eq!(read(&dir.path().join("missing.json")).unwrap(), None);
    let err = read(dir.path()).unwrap_err();
    require_failure(err, "fileio.read_failed", dir.path());
}

#[test]
fn f02_replace_then_read() {
    let dir = TempDir::new("f02");
    let path = dir.path().join("prefs.json");
    replace(&path, br#"{"a":1}"#).unwrap();
    assert_eq!(
        read(&path).unwrap().as_deref(),
        Some(br#"{"a":1}"#.as_slice())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    let empty = dir.path().join("empty");
    replace(&empty, b"").unwrap();
    assert_eq!(read(&empty).unwrap().as_deref(), Some(b"".as_slice()));
}

#[test]
fn f03_replace_existing() {
    let dir = TempDir::new("f03");
    let path = dir.path().join("prefs.json");
    for content in ["first", "second", "third"] {
        replace(&path, content.as_bytes()).unwrap();
        assert_eq!(read(&path).unwrap().unwrap(), content.as_bytes());
    }
    assert_eq!(names(dir.path()), ["prefs.json"]);
}

#[test]
#[cfg(unix)]
fn f04_failed_replace_leaves_target() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("f04");
    let missing = dir.path().join("nope").join("prefs.json");
    let err = replace(&missing, b"x").unwrap_err();
    require_failure(err, "fileio.write_failed", &missing);

    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    let path = locked.join("prefs.json");
    replace(&path, b"original").unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
    let err = replace(&path, b"replacement").unwrap_err();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
    require_failure(err, "fileio.write_failed", &path);
    assert_eq!(read(&path).unwrap().unwrap(), b"original");
    assert_eq!(names(&locked), ["prefs.json"]);
}

#[test]
fn f05_ensure_dir() {
    let dir = TempDir::new("f05");
    let nested = dir.path().join("a").join("b").join("c");
    ensure_dir(&nested).unwrap();
    assert!(fs::metadata(&nested).unwrap().is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&nested).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
    ensure_dir(&nested).unwrap();
    let file = dir.path().join("file");
    fs::write(&file, b"x").unwrap();
    let err = ensure_dir(&file).unwrap_err();
    require_failure(err, "fileio.dir_failed", &file);
}
