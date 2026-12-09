//! publish_with_push_judged: publish_judging with its error as PublishError. It takes no lock: the caller holds `land`
//! and has run recover.
//! No unit test: it answers through publish_judging, which runs git. Covered by tests/publish_zit/catch_up.rs:
//! behind_three_commits, behind_two_weeks_and_thirty_commits, absent_remote_branch_is_created_only_with_catch_up,
//! diverged_remote_is_not_pushed_or_backed_out_with_either_setting and the two killed catch-up cases.

use crate::evidence::EvidenceRule;
use crate::landing::{publish_judging, PublishError, PublishJudged};
use crate::squash::LandRefs;
use gitio::Git;

/// The answer is publish_judging's; the push intent's close failing after the push answered is Oplog with the op
/// log's error.
pub fn publish_with_push_judged(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
) -> Result<PublishJudged, PublishError> {
    publish_judging(git, refs, actor, push, catch_up, rule).map_err(PublishError::from)
}
