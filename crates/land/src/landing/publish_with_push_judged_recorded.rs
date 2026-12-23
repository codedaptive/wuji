use crate::evidence::EvidenceRule;
use crate::landing::{publish_judging, PublishJudged, PublishRecordedError};
use crate::squash::LandRefs;
use gitio::Git;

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
