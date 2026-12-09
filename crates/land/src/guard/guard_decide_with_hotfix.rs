//! guard_decide_with_hotfix: guard_decide_with_evidence, letting origin forward to a commit that holds the hotfix items.
//! guard_decide_with_hotfix_tests covers it.

use oplog::RefMove;

use super::decide_with_evidence::decide_with_evidence;
use super::{GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::{EvidenceRule, HotfixRule};
use crate::LandRefs;

/// Pure. Decides every line as guard_decide_with_evidence does, with one difference: an origin line it would refuse
/// for missing items of `rule.publish` passes when `hotfix_rule` is set and the commit's entry in `evidence` holds
/// every one of its items (missing_items; an empty list requires nothing). With `rule` None an origin forward move is still
/// refused, whatever `hotfix_rule` is. A caller that passes the config's hotfix list to this in place of
/// guard_decide_with_evidence lets a hotfix's push and its local move pass with only the hotfix items held. Like
/// guard_decide_with_evidence it decides no line as a pack's (git's pack-refs); guard_decide_with_packs does.
pub fn guard_decide_with_hotfix(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    evidence: &[OriginEvidence],
) -> GuardVerdict {
    decide_with_evidence(hook, input, refs, op_moves, rule, hotfix_rule, evidence, &[])
}
