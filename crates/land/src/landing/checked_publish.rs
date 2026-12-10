//! CheckedPublish: the answer inside HotfixJudged::Checked of publish_hotfix_recorded and PublishJudged::Checked of
//! publish_with_push_judged_recorded. A bare type with no test of its own: publish_zit's evidence.rs exercises each
//! variant through publish_with_push_judged_recorded, and
//! tests/hotfix_zit (refusals.rs, moved_remote.rs) the hotfix's NoRule, EvidenceMissing and OriginUnevidenced.

use gitio::Oid;

/// Done: the rule held and publish_with_gate (or publish_hotfix_recorded) acted, answering `T`. NoRule: the config has no `evidence` key (for a hotfix, or no `hotfix` list), so nothing was
/// read or written. EvidenceMissing: `commit` (the batch tip, a member's squash, or a hotfix) does not hold the items `names`
/// (as written, in rule order), so nothing was pushed or moved. OriginUnevidenced: someone else moved the remote's
/// origin branch to `found`, which does not hold the rule's `publish` items `names` (for a hotfix, nor the hotfix
/// rule's items); the local origin was not moved and any landing in flight stays as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckedPublish<T> {
    Done(T),
    NoRule,
    EvidenceMissing { commit: Oid, names: Vec<String> },
    OriginUnevidenced { found: Oid, names: Vec<String> },
}
