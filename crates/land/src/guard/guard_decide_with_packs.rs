use wuji_types::RefMove;

use super::decide_with_evidence::decide_with_evidence;
use super::{GuardHook, GuardVerdict, OriginEvidence, RefFacts};
use crate::evidence::{EvidenceRule, HotfixRule};
use crate::LandRefs;

#[allow(clippy::too_many_arguments)]
pub fn guard_decide_with_packs(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    protected: &[String],
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    evidence: &[OriginEvidence],
    packs: &[RefFacts],
) -> GuardVerdict {
    decide_with_evidence(hook, input, refs, protected, op_moves, rule, hotfix_rule, evidence, packs)
}
