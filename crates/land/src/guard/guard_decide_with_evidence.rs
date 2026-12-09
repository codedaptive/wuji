//! guard_decide_with_evidence: guard_decide, then the evidence checks on the origin branch and the evidence refs.
//! guard_decide_with_evidence_tests covers it.

use oplog::RefMove;

use super::decide_with_evidence::decide_with_evidence;
use super::{GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::EvidenceRule;
use crate::LandRefs;

/// Pure. guard_decide(hook, input, refs, op_moves) with no packs first: its refusal is the answer. Otherwise the
/// first refusal over the lines guard_decide reads (a reference-transaction in state `prepared`, a pre-push to the
/// guarded remote):
/// - a line on a ref under `refs/wuji/evidence/` passes only as a creation (old all-zero, new a non-zero oid) that
///   the open intent `op_moves` lists exactly; a symbolic value, a move or a deletion is refused, and so is any line
///   with no open intent.
/// - a line moving `refs/heads/<origin_branch>` to a non-zero oid, even under an open intent, is looked up in
///   `evidence` by its old (None for all-zero) and new, as read_guard_evidence read it: a backward move passes;
///   no entry is refused, since the caller did not read it; with `rule` None it is refused; else it passes only
///   when the entry's names hold every item of `rule.publish` (missing_items; an empty list requires nothing); the
///   refusal names the missing items by evidence_items_text.
///
/// It decides no line as a pack's (git's pack-refs), so such a line is judged as any other create or delete is;
/// guard_decide_with_packs does.
pub fn guard_decide_with_evidence(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    evidence: &[OriginEvidence],
) -> GuardVerdict {
    decide_with_evidence(hook, input, refs, op_moves, rule, None, evidence, &[])
}
