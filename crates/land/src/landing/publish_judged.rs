//! PublishJudged: the answer of publish_with_push_judged and publish_with_push_judged_recorded. A bare type with no
//! test of its own: tests/publish_zit's catch_up.rs exercises each variant.

use crate::landing::{CheckedPublish, PublishOutcome};
use gitio::Oid;

/// Checked: the evidence-checked answer (the remote at expected or at or past the landed commit, one that contains
/// expected taken in, a caught-up remote, push off, or no rule). RemoteBehind: the remote's origin branch is strictly
/// behind the local origin's `expected` at `found` (None: the remote has no origin branch), and catching up was not
/// asked. RemoteDiverged: the remote's origin branch is at `found`, which neither contains `expected` nor is behind
/// it. For both, nothing was pushed, fetched into the origin or moved, and the landing stays in flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishJudged {
    Checked(CheckedPublish<PublishOutcome>),
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
}
