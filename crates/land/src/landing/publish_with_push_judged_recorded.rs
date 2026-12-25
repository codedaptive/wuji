use crate::landing::publish_judging;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{EvidenceRule, LandRefs, PublishJudged, PublishRecordedError};

#[allow(clippy::too_many_arguments)]
pub fn publish_with_push_judged_recorded<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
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
