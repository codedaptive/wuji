//! write_resolution: records one remembered-resolutions store entry, whole or not at all. No unit test: it writes
//! and renames real files; encode_resolution_tests covers the text, and the integration tests in
//! tests/resolution/remembered.rs cover it.

use crate::encode_resolution::encode_resolution;
use crate::resolution_path::resolution_path;
use crate::JoinRunError;
use gitio::Oid;
use std::path::Path;

/// Creates the store folder, writes `blob`'s entry to `<name>.<process id>.tmp` beside `name`, then renames it over
/// `name`, so a reader finds the old entry or the new one, never a torn one. The process id keeps two processes
/// writing the same key off each other's temp file. Every failure is StateWrite naming the folder, the temp file or
/// the entry that failed; a failed rename leaves the temp file behind.
pub(crate) fn write_resolution(common_dir: &Path, name: &str, blob: &Oid) -> Result<(), JoinRunError> {
    let path = resolution_path(common_dir, name);
    // resolution_path always joins `name` onto the folder, so the parent is there.
    let folder = path.parent().unwrap_or(common_dir);
    std::fs::create_dir_all(folder).map_err(|source| JoinRunError::StateWrite { path: folder.to_path_buf(), source })?;
    let temp = path.with_file_name(format!("{name}.{}.tmp", std::process::id()));
    std::fs::write(&temp, encode_resolution(blob))
        .map_err(|source| JoinRunError::StateWrite { path: temp.clone(), source })?;
    std::fs::rename(&temp, &path).map_err(|source| JoinRunError::StateWrite { path: path.clone(), source })
}
