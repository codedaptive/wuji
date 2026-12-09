//! publish_hotfix_recorded: a hotfix publish whose step 1 judges the remote against the local origin, with a push
//! the op log did not record told apart (SPEC-land 11 "publish_hotfix_checked", "Step 1"; 04 "A push not recorded").
//! It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it answers through publish_hotfix_with and judged_remote_step, which run git. Covered by
//! tests/hotfix_zit/judged_remote.rs, and through publish_hotfix_with by the other tests/hotfix_zit files.

use crate::evidence::{EvidenceRule, HotfixRule};
use crate::hotfix::{judged_remote_step, publish_hotfix_with, HotfixJudged};
use crate::landing::PublishRecordedError;
use crate::squash::LandRefs;
use gitio::{Git, Oid};

/// publish_hotfix_with's answers as Checked, with judged_remote_step as step 1 (push on): the remote at or past the
/// hotfix, nothing to push; at the local origin O, the hotfix pushed leased at O with its evidence refs. Otherwise it
/// is judged against O. Containing O, it is taken in (catch_up_origin) and Checked answers;
/// strictly behind O, or with no origin branch, RemoteBehind { found, expected: O }; neither, RemoteDiverged
/// { found, expected: O }; for both nothing is pushed, fetched into the origin or moved. With `catch_up` a remote
/// behind is pushed to instead, leased at `found` (creating the branch when absent), carrying the local origin's
/// unpushed commits with the hotfix and its evidence refs; push off, `catch_up` changes nothing. Errors as Publish,
/// except the push intent's close failing after the push answered (a held op log included, a refused push
/// included): PushNotRecorded { op_id, pushed }, `pushed` whether the remote took the hotfix; the intent stays open
/// and the local origin has not moved.
// Eight arguments: git, refs, actor, push, catch_up, both rules and the hotfix, as cli passes them.
#[allow(clippy::too_many_arguments)]
pub fn publish_hotfix_recorded(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    hotfix: &Oid,
) -> Result<HotfixJudged, PublishRecordedError> {
    publish_hotfix_with(
        git,
        refs,
        actor,
        push,
        rule,
        hotfix_rule,
        hotfix,
        |run, rule, names| judged_remote_step(run, rule, names, catch_up),
        HotfixJudged::Checked,
    )
    .map_err(PublishRecordedError::from)
}
