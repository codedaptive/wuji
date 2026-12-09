//! publish_with_push_judged_recorded: publish_judging with a push the op log did not record told apart
//! (SPEC-land 04 "A push not recorded"). It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it answers through publish_judging, which runs git. Covered by tests/publish_zit/recorded.rs
//! push_landed_close_failed and push_refused_close_failed, and its other answers by tests/publish_zit/catch_up.rs
//! through publish_with_push_judged.

use crate::evidence::EvidenceRule;
use crate::landing::{publish_judging, PublishJudged, PublishRecordedError};
use crate::squash::LandRefs;
use gitio::Git;

/// As publish_with_push_judged, its errors as Publish, except the push intent's close failing after the push answered
/// (a held op log included, a refused push included): PushNotRecorded { op_id, pushed }, `pushed` whether the remote
/// took new; the intent stays open and the local origin has not moved.
pub fn publish_with_push_judged_recorded(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
) -> Result<PublishJudged, PublishRecordedError> {
    publish_judging(git, refs, actor, push, catch_up, rule).map_err(PublishRecordedError::from)
}
