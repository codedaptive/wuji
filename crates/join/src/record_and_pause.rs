//! record_and_pause: a resolve conflicted again: records the round's resolutions, then writes the new pause.
//! No unit test: it runs git and writes real files. The integration tests in tests/resolution (the replay.rs target)
//! cover it: outcomes.rs a later conflict's new pause; put_back.rs the pairs a paused round records carried on to
//! the final op.

use crate::join_state::JoinState;
use crate::pause::pause;
use crate::record_resolutions::record_resolutions;
use crate::{JoinAnswer, JoinRunError, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

/// Pauses a resolve whose continued replay conflicted again. It records the round's resolutions from
/// `resolved_tree` against `state`, the pause it resolved (record_resolutions; SPEC-join WO-join-5), which saves the
/// round's pairs in that state in `git_dir` before it writes the store. It then gives `next` that list of pairs,
/// writes `next` as the new pause in `folder` (pause), and answers Conflicted with no base. A refusal writing the
/// pause leaves the recorded entries and the saved list; a repeat records them again, each key keeping its first
/// before.
pub(crate) fn record_and_pause(
    git: &Git,
    git_dir: &Path,
    folder: &Path,
    mut state: JoinState,
    resolved_tree: &Oid,
    mut next: JoinState,
) -> Result<(JoinAnswer, Option<RequestBase>), JoinRunError> {
    record_resolutions(git, git_dir, &mut state, resolved_tree)?;
    next.resolutions = state.resolutions;
    pause(git, folder, next).map(|answer| (answer, None))
}
