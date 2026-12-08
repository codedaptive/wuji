//! GuardFacts: what `ccwuji guard-hook` reads from the repository for land::guard_decide_with_hotfix when the
//! verdict can depend on it. A bare type; decide_with_intent_tests exercises it.

use land::{EvidenceRule, HotfixRule, OriginEvidence};
use oplog::RefMove;

/// `moves`: the open intent's moves WUJI_OP names (None when it is unset or names no open intent). `rule`: the
/// config's evidence rule (None when the config has none, there is no config, or `evidence` is empty, since the
/// config is read only for a line moving the origin branch to a commit). `hotfix`: the config's hotfix list, read
/// with `rule` (None whenever `rule` is, and when the config has no `hotfix` key). `evidence`: what
/// land::read_guard_evidence read for the input's lines moving the origin branch to a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFacts {
    pub moves: Option<Vec<RefMove>>,
    pub rule: Option<EvidenceRule>,
    pub hotfix: Option<HotfixRule>,
    pub evidence: Vec<OriginEvidence>,
}
