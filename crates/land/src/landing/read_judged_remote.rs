//! read_judged_remote: the remote's origin as decide_publish takes it, with its judged stand, for publish_with_gate's
//! push-on run with the local origin at expected.
//! No unit test: it reads the remote, fetches and appends the op log; its decisions are push_intent_close and
//! decide_remote_stand (push_intent_close_tests, decide_remote_stand_tests). Covered through
//! publish_with_push_judged_recorded by tests/publish_zit: publishing.rs and repeats.rs (a remote at expected, at or past new,
//! or containing expected) and catch_up.rs (behind, absent, diverged, and the killed catch-up repeats).

use crate::landing::{judge_remote, push_landed, remote_origin, settle_push_intent, Judging, LandingState};
use crate::landing::{PublishError, RemoteStand};
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use std::path::Path;

/// With expected = the state's origin_at_start and new = its newest member's integration: reads the remote
/// (remote_origin) and whether the push landed (push_landed: the remote at or past new), and closes a push intent to
/// new left open by an earlier run from it (settle_push_intent). The remote is new when the push landed, else as read.
/// A remote neither landed nor at expected (absent included) is judged against expected (judge_remote); at expected
/// the stand is None.
pub(crate) fn read_judged_remote(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    judging: Judging,
) -> Result<(Option<Oid>, Option<RemoteStand>), PublishError> {
    let (expected, new) = (&state.origin_at_start, &state.newest.integration);
    let remote = remote_origin(git, refs)?;
    let landed = push_landed(git, refs, remote.as_ref(), expected, new)?;
    settle_push_intent(common, refs, new, remote.as_ref(), landed)?;
    if landed {
        return Ok((Some(new.clone()), None));
    }
    let stand = match judging {
        Judging::On { .. } if remote.as_ref() != Some(expected) => judge_remote(git, refs, expected)?,
        Judging::On { .. } => None,
    };
    Ok((remote, stand))
}
