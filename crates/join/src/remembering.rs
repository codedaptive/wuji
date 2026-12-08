//! Remembering: whether a replay reads the remembered-resolutions store (SPEC-join WO-join-5). A declaration only.

/// On for join's own replay (replay, and resolve's continued replay); Off for replay_mapped, replay_mapped_by_id and
/// absorb's rewrite, which replay commits without consulting resolutions recorded for joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Remembering {
    On,
    Off,
}
