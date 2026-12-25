use crate::{LandRefs, RefMove};

use super::{guard_decide, GuardHook, GuardVerdict, RefFacts};

pub fn guard_decide_with_packs(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    protected: &[String],
    op_moves: Option<&[RefMove]>,
    packs: &[RefFacts],
) -> GuardVerdict {
    guard_decide(hook, input, refs, protected, op_moves, packs)
}
