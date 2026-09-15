//! The foundation's first filesystem primitives: read one file telling
//! absence from failure, replace one file's whole content atomically and
//! durably, and ensure a directory exists. Consuming applications own save
//! and conflict rules.
#![doc = include_str!("CONTRACT.md")]

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::shared::errors::{Failure, Kind};

#[cfg(test)]
mod tests;

/// The file's content, or `None` when the path is missing.
pub(crate) fn read(path: &Path) -> Result<Option<Vec<u8>>, Failure> {
    match fs::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(failure(
            "fileio.read_failed",
            "file could not be read",
            path,
            err,
        )),
    }
}

/// Writes `data` to a temporary file beside `path`, flushes it, renames it
/// over `path` and flushes the directory. The target is always either its
/// previous or its new complete content. The parent directory must exist.
pub(crate) fn replace(path: &Path, data: &[u8]) -> Result<(), Failure> {
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let temp = temp_name(&dir, path).map_err(|err| {
        failure(
            "fileio.write_failed",
            "file could not be written",
            path,
            err,
        )
    })?;
    if let Err(err) = write_temp(&temp, data) {
        let _ = fs::remove_file(&temp);
        return Err(failure(
            "fileio.write_failed",
            "file could not be written",
            path,
            err,
        ));
    }
    if let Err(err) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(failure(
            "fileio.write_failed",
            "file could not be written",
            path,
            err,
        ));
    }
    sync_dir(&dir).map_err(|err| {
        failure(
            "fileio.write_failed",
            "file could not be written",
            path,
            err,
        )
    })
}

/// Creates `path` and its parents; an existing directory is a no-op.
pub(crate) fn ensure_dir(path: &Path) -> Result<(), Failure> {
    create_dir_all(path).map_err(|err| {
        failure(
            "fileio.dir_failed",
            "directory could not be created",
            path,
            err,
        )
    })?;
    let metadata = fs::metadata(path).map_err(|err| {
        failure(
            "fileio.dir_failed",
            "directory could not be created",
            path,
            err,
        )
    })?;
    if !metadata.is_dir() {
        return Err(failure(
            "fileio.dir_failed",
            "directory could not be created",
            path,
            io::Error::other("path is not a directory"),
        ));
    }
    Ok(())
}

fn temp_name(dir: &Path, path: &Path) -> io::Result<PathBuf> {
    let base = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::other("path has no file name"))?;
    let mut suffix = [0u8; 8];
    getrandom::fill(&mut suffix).map_err(|err| io::Error::other(err.to_string()))?;
    let hex: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
    Ok(dir.join(format!(".{base}.{hex}.tmp")))
}

fn write_temp(temp: &Path, data: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(temp)?;
    file.write_all(data)?;
    file.sync_all()
}

#[cfg(unix)]
fn create_dir_all(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}

#[cfg(not(unix))]
fn create_dir_all(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

#[cfg(unix)]
fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

#[cfg(not(unix))]
fn sync_dir(_: &Path) -> io::Result<()> {
    Ok(())
}

fn failure(
    error_type: &'static str,
    message: &'static str,
    path: &Path,
    cause: io::Error,
) -> Failure {
    Failure::new(Kind::Unavailable, message)
        .with_type(error_type)
        .with_detail("path", path.display().to_string())
        .with_source(cause)
}
