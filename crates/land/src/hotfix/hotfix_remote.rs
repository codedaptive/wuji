//! HotfixRemote: what a judged hotfix's step 1 does with the remote, as decide_hotfix_remote answers it. A bare type;
//! decide_hotfix_remote_tests takes each variant.

use crate::landing::RemoteStand;
use gitio::Oid;

/// Landed: the remote is at or past the hotfix, nothing to push. Push: push the hotfix leased at `lease` (None: the
/// remote has no origin branch, and the push creates it). TakeIn: the remote contains the local origin; it is caught
/// up (catch_up_origin). Stood: the remote is behind the local origin or diverged from it, and nothing moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HotfixRemote {
    Landed,
    Push { lease: Option<Oid> },
    TakeIn,
    Stood(RemoteStand),
}
