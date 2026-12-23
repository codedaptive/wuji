use wuji_api::GitObjects;
use super::lines::apply_hunks;
use wuji_types::LineHunk;
use super::{HomedHunk, PathText};
use crate::JoinRunError;
use wuji_types::Oid;

pub(crate) fn folded_tree<G: ?Sized + GitObjects>(
    git: &G,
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
