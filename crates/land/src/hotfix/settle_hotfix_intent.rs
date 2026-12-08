//! settle_hotfix_intent: on a repeat, a hotfix closes a push intent an earlier run left open, from what the remote
//! holds now: recover leaves such an intent open, and only the hotfix's step 1 reads the remote.
//! No unit test: it reads and appends the op log; its decision is push_intent_close (push_intent_close_tests).
//! Covered by tests/hotfix_zit: kills.rs killed_between_push_and_local_move_recovers_once (no intent left open by
//! then: nothing written) and every push-on case (none open: nothing written).

use crate::hotfix::read_hotfix_intent;
use crate::landing::{push_intent_close, PublishError, PushIntentState};
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::close_intent;
use std::path::Path;

/// The push intent read_hotfix_intent finds open for `origin` to `hotfix` is closed once through close_intent with
/// push_intent_close(`remote`, `landed`, the origin ref): Done when the push landed (the remote at or past the
/// hotfix, as push_landed answers), else Failed naming what the remote holds. None open: nothing is written. Reading
/// or appending the log failing is Oplog.
pub(crate) fn settle_hotfix_intent(
    common: &Path,
    refs: &LandRefs,
    origin: &Oid,
    hotfix: &Oid,
    remote: Option<&Oid>,
    landed: bool,
) -> Result<(), PublishError> {
    let PushIntentState::Open { op_id } = read_hotfix_intent(common, refs, origin, hotfix)? else {
        return Ok(());
    };
    let refname = format!("refs/heads/{}", refs.origin_branch);
    close_intent(common, &op_id, push_intent_close(remote, landed, &refname)).map_err(PublishError::Oplog)?;
    Ok(())
}
