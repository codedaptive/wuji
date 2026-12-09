//! pack_line: whether one reference-transaction line is git's pack-refs writing a ref it does not move. No sibling
//! unit test: guard_decide_with_packs_tests covers it through guard_decide_with_packs (creates and deletes, facts that
//! match and do not, no facts, moves and both-zero lines).

use gitio::Oid;

use super::is_zero::is_zero;
use super::RefFacts;

/// A pack gives a create `0… X` (the copy into packed-refs) when `refname` already resolves to X, and a delete
/// `X 0…` (the loose file's removal) when packed-refs already holds X for it; either way the ref resolves to X after.
/// The first entry of `packs` for `refname` decides; with none, or a line that is neither a create nor a delete,
/// it is not a pack's. Which refs it may apply to is the caller's to judge.
pub(crate) fn pack_line(packs: &[RefFacts], refname: &str, old: &Oid, new: &Oid) -> bool {
    let Some(facts) = packs.iter().find(|f| f.refname == refname) else {
        return false;
    };
    match (is_zero(old), is_zero(new)) {
        (true, false) => facts.resolved.as_ref() == Some(new),
        (false, true) => facts.packed.as_ref() == Some(old),
        _ => false,
    }
}
