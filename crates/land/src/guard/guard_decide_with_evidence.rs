use wuji_types::RefMove;

use super::decide_with_evidence::decide_with_evidence;
use super::{GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::EvidenceRule;
use crate::LandRefs;

pub fn guard_decide_with_evidence(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    protected: &[String],
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    evidence: &[OriginEvidence],
) -> GuardVerdict {
    decide_with_evidence(hook, input, refs, protected, op_moves, rule, None, evidence, &[])
}
