//! Reading and writing files for commands: a size cap before reading, and writes that never
//! leave a half-written file behind.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use crate::output::Failure;

/// A file error, named with its path.
pub fn io_failure(path: &Path, e: &std::io::Error) -> Failure {
    Failure::Usage(format!("{}: {e}", path.display()))
}

/// Reads at most `max` bytes of a regular file.
pub fn read_capped(path: &Path, max: u64) -> Result<Vec<u8>, Failure> {
    let file = std::fs::File::open(path).map_err(|e| io_failure(path, &e))?;
    let meta = file.metadata().map_err(|e| io_failure(path, &e))?;
    if !meta.is_file() {
        return Err(Failure::Usage(format!(
            "{}: not a regular file",
            path.display()
        )));
    }
    if meta.len() > max {
        return Err(Failure::Usage(format!(
            "{}: {} bytes, more than the {max} allowed",
            path.display(),
            meta.len()
        )));
    }
    let mut bytes = Vec::new();
    file.take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| io_failure(path, &e))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max {
        return Err(Failure::Usage(format!(
            "{}: grew past {max} bytes while reading",
            path.display()
        )));
    }
    Ok(bytes)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".zbot-tmp");
    path.with_file_name(name)
}

/// Writes `bytes` to `path` through a temporary file and a rename, so readers never see a
/// partial file. Replaces an existing file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let tmp = temp_path(path);
    std::fs::write(&tmp, bytes)
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            io_failure(path, &e)
        })
}

/// Creates `path` with `text`; never replaces a file.
pub fn write_new(path: &Path, text: &str) -> Result<(), Failure> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_failure(parent, &e))?;
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()))
        .map_err(|e| io_failure(path, &e))
}
