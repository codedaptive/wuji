use wuji_api::{GitHistory, GitObjects};
use wuji_types::{ContinueLine, JoinError, Oid};

pub fn continue_line<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    commit: &Oid,
    remaining: &[Oid],
    tip: &Oid,
) -> Result<ContinueLine, JoinError> {
    let line = git.first_parent_list(commit, tip)?;
    let on_line = match line.first() {
        Some(oldest) => git.commit_info(oldest)?.parents.first() == Some(commit),
        None => commit == tip,
    };
    if !on_line {
        return Err(JoinError::PausedOffLine { paused: commit.clone(), tip: tip.clone() });
    }
    let (replay, not_replayed) = remaining.iter().cloned().partition(|saved| line.contains(saved));
    Ok(ContinueLine { replay, not_replayed })
}
