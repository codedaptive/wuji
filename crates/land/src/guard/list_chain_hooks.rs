//! list_chain_hooks: the git hook names a chain folder holds files for. It reads a folder, so it has no unit test;
//! its choice of names is chain_hook_names, with chain_hook_names_tests. tests/guard_zit/chain.rs runs it through
//! guard_install_chained (a README and a folder named post-merge skipped) and guard_chain_status.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::chain_hook_names::chain_hook_names;
use super::GuardError;

/// chain_hook_names over the entries of `dir` whose name is UTF-8 and that are files, or symlinks to files. No folder
/// at `dir`: empty. Any other failure to read it is Io naming `dir`.
pub(crate) fn list_chain_hooks(dir: &Path) -> Result<Vec<&'static str>, GuardError> {
    let io = |error| GuardError::Io { path: dir.to_path_buf(), error };
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(io(error)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(io)?.path();
        if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
            if fs::metadata(&path).is_ok_and(|meta| meta.is_file()) {
                files.push(name.to_string());
            }
        }
    }
    Ok(chain_hook_names(&files))
}
