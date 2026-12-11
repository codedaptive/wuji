//! mootx01_candidates: the files mootx01 may be, in the order they are tried (SPEC-cli 01, "The MOOT-aware mode":
//! found "as it finds git", SPEC-gitio, on the absolute PATH entries only; on Windows as `mootx01.exe` only, never
//! through PATHEXT's other endings).

use std::ffi::OsStr;
use std::path::PathBuf;

/// Each absolute entry of `path` (a PATH value) in order, empty and relative entries skipped, joined with
/// "mootx01", or with "mootx01.exe" when `windows`. Empty when `path` is None.
pub fn mootx01_candidates(path: Option<&OsStr>, windows: bool) -> Vec<PathBuf> {
    let Some(path) = path else {
        return Vec::new();
    };
    let name = if windows { "mootx01.exe" } else { "mootx01" };
    std::env::split_paths(path).filter(|dir| dir.is_absolute()).map(|dir| dir.join(name)).collect()
}
