//! left_out_by_folder: which of a folder's paths a folder form's snapshot leaves out by folder name, so status can
//! say so. For every name ccvcslib accepts, it matches the way gitio's Exclude::Folder leaves a folder out; a name
//! with an empty, `.` or `..` part is passed on by gitio and refused by ccvcslib before git runs.
//! Reads BUILT_IN_FOLDERS like folder_excludes.

use crate::built_in_folders::BUILT_IN_FOLDERS;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

/// Of `paths`, those under a folder snapshot_folder leaves out at any depth: a name in BUILT_IN_FOLDERS or one of
/// `extra_folders`. A path is under a name when a contiguous run of the path's parts before its last part equals
/// the name's parts (the name split on '/'): `build/out` matches `x/build/out/y`, not `build/y/out/z`, and not
/// `x/build/out`, whose last part is its own name, never a folder part. Empty parts of a name are dropped, so a
/// name with no non-empty part (``, `/`) matches nothing. Pure: no git, no file read; paths need not be UTF-8. The
/// result keeps the order given, each path once, at its first place.
pub fn left_out_by_folder(paths: &[PathBuf], extra_folders: &[String]) -> Vec<PathBuf> {
    let names: Vec<Vec<&OsStr>> = BUILT_IN_FOLDERS
        .iter()
        .copied()
        .chain(extra_folders.iter().map(String::as_str))
        .map(|name| name.split('/').filter(|part| !part.is_empty()).map(OsStr::new).collect::<Vec<_>>())
        .filter(|parts| !parts.is_empty())
        .collect();
    let mut left_out: Vec<PathBuf> = Vec::new();
    for path in paths {
        if !left_out.contains(path) && names.iter().any(|name| under(path, name)) {
            left_out.push(path.clone());
        }
    }
    left_out
}

/// Whether a contiguous run of `path`'s folder parts (every normal part but the last) equals `name`, non-empty.
fn under(path: &Path, name: &[&OsStr]) -> bool {
    let mut parts: Vec<&OsStr> = path
        .components()
        .filter_map(|part| match part {
            Component::Normal(text) => Some(text),
            _ => None,
        })
        .collect();
    parts.pop();
    parts.windows(name.len()).any(|run| run == name)
}
