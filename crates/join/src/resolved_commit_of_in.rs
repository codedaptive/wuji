//! resolved_commit_of_in: the resolved commit's rule, over any ReplayGit. resolved_commit_of_in_tests covers the
//! commit written and the refusal of an empty author date.

use crate::replay_git::ReplayGit;
use crate::JoinError;
use gitio::Oid;

/// Writes a commit of `resolved_tree` on `replayed_tip`, with `commit`'s message (trailers and change ID kept) and
/// author (its raw date unchanged); the committer is left to git's own identity, as replay_commit does. A `commit`
/// whose author date is empty is refused before any commit is written, since commit_tree cannot hand an empty date
/// back unchanged.
pub(crate) fn resolved_commit_of_in(
    git: &impl ReplayGit,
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
