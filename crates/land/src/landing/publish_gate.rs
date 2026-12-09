//! PublishGate: where publish_with_gate asks its gate. A bare type; publish_with_gate builds it, evidence_gate reads
//! Publish and Fetched (exercised by publish_zit's evidence.rs) and publish_with_push_judged's gate Stood (catch_up.rs).

use crate::landing::{LandingState, RemoteStand};
use gitio::Oid;

/// Publish: the landing in `state` is about to be published (pushed, caught up, or with push off moved onto the local
/// origin). Fetched: someone else moved the remote's origin branch to `found`, fetched with its evidence refs, and
/// the local origin is about to be fast-forwarded onto it. Stood: asked only under Judging::On, the remote judged
/// `stand` against `expected` (before a push, or after a refused one); Break answers it with nothing moved, Continue
/// takes the remote in as a moved one.
pub(crate) enum PublishGate<'a> {
    Publish { state: &'a LandingState },
    Fetched { found: &'a Oid },
    Stood { stand: &'a RemoteStand, expected: &'a Oid },
}
