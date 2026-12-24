use crate::evidence::EvidenceRule;
use crate::landing::{publish_judging, PublishJudged, PublishRecordedError};
use crate::squash::LandRefs;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};

#[allow(clippy::too_many_arguments)]
pub fn publish_with_push_judged_recorded<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
) -> Result<PublishJudged, PublishRecordedError> {
    publish_judging(git, log, origin, fs, refs, actor, push, catch_up, rule)
        .map_err(PublishRecordedError::from)
}
