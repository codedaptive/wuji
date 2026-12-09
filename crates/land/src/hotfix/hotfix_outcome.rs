//! HotfixOutcome: what publish_hotfix_recorded did when the rules held (SPEC-land 11). A bare type with no test of its
//! own: tests/hotfix_zit exercises each variant (publishing.rs Published, moved_remote.rs OriginMoved, refusals.rs
//! NotOnOrigin).

use gitio::Oid;

/// Published: the local origin stands at the hotfix `origin`; `integration_followed` when integration moved with it
/// (no landing in flight and integration at the old origin); `pushed` when this hotfix's push intent closed done.
/// OriginMoved: someone else moved the remote's origin branch to `found`, which the local origin now stands at; the
/// fix is to be put on `found` and published again. NotOnOrigin: the hotfix's `parents` are not exactly the local
/// origin `origin`, so nothing was read further or moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixOutcome {
    Published { origin: Oid, integration_followed: bool, pushed: bool },
    OriginMoved { found: Oid },
    NotOnOrigin { parents: Vec<Oid>, origin: Oid },
}
