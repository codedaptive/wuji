//! decide_remote_stand: how a remote's origin branch found away from expected is judged (SPEC-land 04, step 1).
//! decide_remote_stand_tests covers every branch.

use crate::landing::RemoteStand;
use gitio::Oid;

/// `found` (the remote's origin tip, None when the remote has no origin branch) against expected, in order: absent,
/// Behind { found: None }; `contains_expected` (expected is an ancestor of found), None: the remote moved on and
/// publish takes it in (OriginMoved); `behind_expected` (found is an ancestor of expected), Behind { found };
/// otherwise Diverged { found }.
pub(crate) fn decide_remote_stand(
    found: Option<Oid>,
    contains_expected: bool,
    behind_expected: bool,
) -> Option<RemoteStand> {
    let Some(found) = found else {
        return Some(RemoteStand::Behind { found: None });
    };
    if contains_expected {
        return None;
    }
    if behind_expected {
        return Some(RemoteStand::Behind { found: Some(found) });
    }
    Some(RemoteStand::Diverged { found })
}
