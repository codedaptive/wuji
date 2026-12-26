use crate::strip_verbatim_prefix;
use std::io;
use std::path::PathBuf;
use tempfile::TempDir;

pub(crate) fn temp_canonical_dir() -> io::Result<(TempDir, PathBuf)> {
    let directory = tempfile::Builder::new().prefix("wuji-test-").tempdir()?;
    let path = strip_verbatim_prefix(&directory.path().canonicalize()?);
    Ok((directory, path))
}
