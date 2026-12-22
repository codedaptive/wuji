//! folded_tree: T's tree with some homed hunks applied. No unit test: it writes blobs and a tree with git;
//! apply_hunks_tests covers the bytes, and the absorb ZITs in crates/join/tests/absorb/main.rs cover it through
//! absorb's rewrite and check.

use super::lines::apply_hunks;
use wuji_types::LineHunk;
use super::{HomedHunk, PathText};
use crate::JoinRunError;
use gitio::{Git, Oid};

/// The tree of `t` (the request tip) with each path of `texts` that has hunks among `hunks` set to a blob of T's
/// bytes with those hunks applied, in the order given, through gitio's tree_with_blobs, which keeps each path's
/// kind. With no such path it is T's tree itself, and nothing is written.
pub(crate) fn folded_tree(
    git: &Git,
    t: &Oid,
    texts: &[PathText],
    hunks: &[&HomedHunk],
) -> Result<Oid, JoinRunError> {
    let t_tree = git.commit_info(t).map_err(JoinRunError::Git)?.tree;
    let mut blobs = Vec::new();
    for text in texts {
        let path_hunks: Vec<LineHunk> =
            hunks.iter().filter(|homed| homed.path == text.path).map(|homed| homed.hunk).collect();
        if path_hunks.is_empty() {
            continue;
        }
        let blob = git.write_blob(&apply_hunks(&text.t, &text.folder, &path_hunks)).map_err(JoinRunError::Git)?;
        blobs.push((text.path.clone(), blob));
    }
    if blobs.is_empty() {
        return Ok(t_tree);
    }
    git.tree_with_blobs(&t_tree, &blobs).map_err(JoinRunError::Git)
}
