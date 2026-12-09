//! decide_put_back: the step put_back_resolutions takes for one recorded store key. decide_put_back_tests covers
//! each step and the precedence of Back over SetTo when before and after are the same blob.

use crate::put_back_step::PutBackStep;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;

/// `now` is the blob the store entry for `pair.key` holds (None: no readable entry). Back when it holds the pair's
/// before (no entry when before is none), checked first so a pair whose before and after are the same is back
/// already. Else, when it holds the pair's after: SetTo the before, or Remove when before is none. Anything else,
/// another blob or no entry where before was a blob, is Kept.
pub(crate) fn decide_put_back(pair: &ResolutionPair, now: Option<&Oid>) -> PutBackStep {
    if now == pair.before.as_ref() {
        return PutBackStep::Back;
    }
    if now != Some(&pair.after) {
        return PutBackStep::Kept;
    }
    match &pair.before {
        Some(before) => PutBackStep::SetTo(before.clone()),
        None => PutBackStep::Remove,
    }
}
