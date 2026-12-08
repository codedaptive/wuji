//! record_and_pause: a resolve conflicted again: records the round's resolutions, then writes the new pause.
//! No unit test: it runs git and writes real files. The integration tests in tests/resolution (the replay.rs target)
//! cover it: outcomes.rs a later conflict's new pause; no test reads the entries this path records.

use crate::join_state::JoinState;
use crate::pause::pause;
use crate::record_resolutions::record_resolutions;
use crate::{JoinAnswer, JoinRunError, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

/// Pauses a resolve whose continued replay conflicted again. It records the round's resolutions from
/// `resolved_tree` against `state`, the pause it resolved (record_resolutions; SPEC-join WO-join-5), just before it
/// writes `next` as the new pause in `folder` (pause), and answers Conflicted with no base. A refusal writing the
/// pause leaves the recorded entries; a repeat records them again.
pub(crate) fn record_and_pause(
    git: &Git,
    folder: &Path,
    state: &JoinState,
    resolved_tree: &Oid,
    next: JoinState,
) -> Result<(JoinAnswer, Option<RequestBase>), JoinRunError> {
    record_resolutions(git, state, resolved_tree)?;
    pause(git, folder, next).map(|answer| (answer, None))
}
