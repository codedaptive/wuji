use wuji_api::GitObjects;
use wuji_types::{pick_wuji_trailers, wuji_trailer_pairs, FolderError, Oid, Person};

use super::{remade_message, remade_trailers, Remake};

pub(super) fn remade_commit<G: GitObjects + ?Sized>(
    git: &G,
    zone: &str,
    request: &str,
    remake: &Remake,
    author: Option<&Person>,
) -> Result<Oid, FolderError> {
    let parent = git.commit_info(&remake.parent).map_err(FolderError::Git)?;
    let parent_trailers = git
        .trailers(&parent.message)
        .ok()
        .and_then(|pairs| pick_wuji_trailers(&pairs).ok());
    let trailers = remade_trailers(zone, request, parent_trailers.as_ref());
    let message = git
        .with_trailers(&remade_message(request, remake.k), &wuji_trailer_pairs(&trailers))
        .map_err(FolderError::Git)?;
    git.commit_tree(
        &remake.tree,
        std::slice::from_ref(&remake.parent),
        &message,
        author,
        author,
    )
    .map_err(FolderError::Git)
}
