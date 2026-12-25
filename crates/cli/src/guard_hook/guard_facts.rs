//! GuardFacts: what `ccwuji guard-hook` reads from the repository for land::guard_decide_with_packs when the
//! verdict can depend on it. A bare type; decide_with_intent_tests exercises it.

use land::{EvidenceRule, HotfixRule, OriginEvidence, RefFacts};
use wuji_types::RefMove;

/// `moves`: the open intent's moves WUJI_OP names (None when it is unset or names no open intent). `rule`: the
/// config's evidence rule (None when the config has none, there is no config, or `evidence` is empty or all pack-refs
/// copies of origin, since the config is read only when needs_rule is true). `hotfix`: the config's hotfix
/// list, read with `rule` (None whenever `rule` is, and when the config has no `hotfix` key). `evidence`: what
/// land::read_guard_evidence read for the input's lines creating or moving the origin branch to a commit. `packs`:
/// what land::read_guard_packs read for this hook run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFacts {
    pub moves: Option<Vec<RefMove>>,
    pub rule: Option<EvidenceRule>,
    pub hotfix: Option<HotfixRule>,
    pub evidence: Vec<OriginEvidence>,
    pub packs: Vec<RefFacts>,
}
