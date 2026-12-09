//! guard_decide_with_packs: guard_decide_with_hotfix, letting git's pack-refs through on the guarded and evidence
//! refs. guard_decide_with_packs_tests covers it.

use oplog::RefMove;

use super::decide_with_evidence::decide_with_evidence;
use super::{GuardHook, GuardVerdict, OriginEvidence, RefFacts};
use crate::evidence::{EvidenceRule, HotfixRule};
use crate::LandRefs;

/// Pure. Decides as guard_decide_with_hotfix does, with one difference: in a reference-transaction in state
/// `prepared`, a create `0… X` on `refs/heads/<origin_branch>`, `refs/heads/<integration_branch>` or a ref under
/// `refs/wuji/evidence/` is allowed when `packs` says the ref resolves to X, and a delete `X 0…` when `packs` says
/// packed-refs holds X for it. That is git's pack-refs; such a line moves nothing, so it needs no intent and no
/// publish evidence. The first entry of `packs` for a ref is its facts. A pre-push never consults `packs`. With
/// `packs` empty it decides exactly as guard_decide_with_hotfix. The caller reads `packs` with read_guard_packs.
#[allow(clippy::too_many_arguments)] // why: each is one fact the caller read, kept apart so the decision stays pure
pub fn guard_decide_with_packs(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    evidence: &[OriginEvidence],
    packs: &[RefFacts],
) -> GuardVerdict {
    decide_with_evidence(hook, input, refs, op_moves, rule, hotfix_rule, evidence, packs)
}
