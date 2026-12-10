//! decide_hotfix_remote: a judged hotfix's step 1 decision (SPEC-land 11, "Step 1"). decide_hotfix_remote_tests
//! covers every branch.

use crate::hotfix::HotfixRemote;
use crate::landing::RemoteStand;
use gitio::Oid;

/// In order: the push `landed` (the remote at or past the hotfix), Landed; the `remote` at the local `origin` O,
/// Push leased at O. Otherwise by `stand`, judge_remote's answer for that remote against O: None (the remote
/// contains O), TakeIn; Behind { found } with `catch_up`, Push leased at found (None creates the branch); Behind
/// without `catch_up`, or Diverged, Stood with it.
pub(crate) fn decide_hotfix_remote(
    landed: bool,
    remote: Option<&Oid>,
    origin: &Oid,
    stand: Option<&RemoteStand>,
    catch_up: bool,
) -> HotfixRemote {
    if landed {
        return HotfixRemote::Landed;
    }
    if remote == Some(origin) {
        return HotfixRemote::Push { lease: Some(origin.clone()) };
    }
    match stand {
        None => HotfixRemote::TakeIn,
        Some(RemoteStand::Behind { found }) if catch_up => HotfixRemote::Push { lease: found.clone() },
        Some(stand) => HotfixRemote::Stood(stand.clone()),
    }
}
