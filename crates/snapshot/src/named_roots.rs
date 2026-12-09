//! named_roots: a save's named paths made ready to match against changed paths (SPEC-snapshot WO-snapshot-3, "Named
//! paths only"). Its tests are in named_roots_tests.rs. Its callers are committed_paths and refused_paths.

use std::path::{Component, PathBuf};

/// Each of `named` with its `.` parts dropped, in `named`'s order, one output per input. A named folder covers what is
/// under it and `.` is the folder's top, yet a changed path such as `src/a` is not under `./src` or `.` part by part;
/// without its `.` parts the path matches. An all-`.` path gives the empty path, which at_or_under finds every path
/// under, so `.` covers the whole tree.
pub(crate) fn named_roots(named: &[PathBuf]) -> Vec<PathBuf> {
    named
        .iter()
        .map(|path| path.components().filter(|part| *part != Component::CurDir).collect())
        .collect()
}
