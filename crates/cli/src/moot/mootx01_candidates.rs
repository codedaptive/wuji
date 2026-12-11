//! mootx01_candidates: the files mootx01 may be, in the order they are tried (SPEC-cli 01, "The MOOT-aware mode":
//! found "as it finds git", SPEC-gitio, which ccvcslib's git_program does on the absolute PATH entries only).

use std::ffi::OsStr;
use std::path::PathBuf;

/// The extensions tried when PATHEXT is unset: ccvcslib's git lookup tries ".EXE" alone.
const DEFAULT_PATHEXT: &str = ".EXE";

/// Each absolute entry of `path` (a PATH value) in order, empty and relative entries skipped, joined with
/// "mootx01"; when `windows`, joined instead with "mootx01" plus each non-empty `pathext` extension in its order,
/// lowercased, ".EXE" when `pathext` is None, as ccvcslib's git lookup does (so a PATHEXT set but empty, or only
/// ';', names no file). Empty when `path` is None.
pub fn mootx01_candidates(path: Option<&OsStr>, pathext: Option<&OsStr>, windows: bool) -> Vec<PathBuf> {
    let Some(path) = path else {
        return Vec::new();
    };
    let names = names(pathext, windows);
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .collect()
}

fn names(pathext: Option<&OsStr>, windows: bool) -> Vec<String> {
    if !windows {
        return vec!["mootx01".to_string()];
    }
    pathext
        .map_or_else(|| DEFAULT_PATHEXT.to_string(), |exts| exts.to_string_lossy().into_owned())
        .split(';')
        .filter(|ext| !ext.is_empty())
        .map(|ext| format!("mootx01{}", ext.to_ascii_lowercase()))
        .collect()
}
