use wuji_types::{guard_decide_with_packs, GuardHook, GuardVerdict, LandRefs};

use super::GuardFacts;

/// A line no hook's input parser can read: non-empty, so the guard does not drop it as it drops empty lines, and
/// with no space, so it has neither the 3 fields of a transaction line nor the 4 of a pre-push line.
const UNREADABLE: &str = "unreadable";

pub fn decide_with_intent<E>(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    protected: &[String],
    read_facts: impl FnOnce() -> Result<GuardFacts, E>,
) -> Result<GuardVerdict, E> {
    if guard_decide_with_packs(hook, UNREADABLE, refs, protected, None, None, None, &[], &[]) == GuardVerdict::Allow {
        return Ok(guard_decide_with_packs(hook, input, refs, protected, None, None, None, &[], &[]));
    }
    let facts = read_facts()?;
    let (moves, rule, hotfix) = (facts.moves.as_deref(), facts.rule.as_ref(), facts.hotfix.as_ref());
    Ok(guard_decide_with_packs(hook, input, refs, protected, moves, rule, hotfix, &facts.evidence, &facts.packs))
}
