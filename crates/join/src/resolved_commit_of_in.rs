use wuji_api::GitObjects;
use crate::JoinError;
use wuji_types::Oid;

pub(crate) fn resolved_commit_of_in<G: ?Sized + GitObjects>(
    git: &G,
    commit: &Oid,
    replayed_tip: &Oid,
    resolved_tree: &Oid,
) -> Result<Oid, JoinError> {
    let info = git.commit_info(commit)?;
    if info.author.date.as_deref() == Some("") {
        return Err(JoinError::EmptyAuthorDate(commit.clone()));
    }
    Ok(git.commit_tree(resolved_tree, std::slice::from_ref(replayed_tip), &info.message, Some(&info.author), None)?)
}
