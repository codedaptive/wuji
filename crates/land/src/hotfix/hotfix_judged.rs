//! HotfixJudged: the answer of publish_hotfix_recorded (SPEC-land 11, "Step 1"). A bare type with no test of its
//! own: tests/hotfix_zit/judged_remote.rs exercises each variant.

use crate::hotfix::HotfixOutcome;
use crate::landing::CheckedPublish;
use gitio::Oid;

/// Checked: publish_hotfix_recorded's CheckedPublish (the push landed or the remote at or past the hotfix, a remote
/// that contains the local origin taken in, push off, or a refusal before step 1). RemoteBehind: the remote's origin
/// branch is strictly behind the local origin `expected` (O) at `found` (None: the remote has no origin branch), and
/// catching up was not asked. RemoteDiverged: the remote's origin branch is at `found`, which neither contains
/// `expected` nor is behind it. For both, nothing was pushed, fetched into the origin or moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixJudged {
    Checked(CheckedPublish<HotfixOutcome>),
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
}
