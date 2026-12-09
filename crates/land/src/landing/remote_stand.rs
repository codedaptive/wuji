//! RemoteStand: where the remote's origin branch stands against the landing's expected origin when it holds neither
//! expected nor the landed commit and does not contain expected. A bare type; decide_remote_stand_tests exercises each
//! variant, and tests/publish_zit/catch_up.rs reaches both through publish_with_push_judged_recorded.

use gitio::Oid;

/// Behind: the remote is strictly behind expected (`found` is an ancestor of it: the local origin holds commits never
/// pushed), or has no origin branch (`found` None). Diverged: `found` neither contains expected nor is behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RemoteStand {
    Behind { found: Option<Oid> },
    Diverged { found: Oid },
}
