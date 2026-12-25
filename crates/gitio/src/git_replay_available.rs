use crate::replay_available_from_vcs::replay_available_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

pub(crate) fn git_replay_available(git: &Git) -> Result<bool, GitError> {
    replay_available_from_vcs(GitVcs::default().can_replay(&git.repo))
}
