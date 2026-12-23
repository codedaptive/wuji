use wuji_types::Oid;

/// The one move (or none) a join makes, chosen by decide_join.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum JoinDecision {
    /// The request tip is already in the zone; nothing moves.
    Joined,
    /// The zone ref moves forward from the zone tip to the request tip.
    FastForward { from: Oid, to: Oid },
    /// The request's commits after `base` (the fork), or after the later start replay_start chooses, are replayed onto
    /// the zone tip `onto`.
    Replay { base: Oid, onto: Oid },
    /// The request and the zone share no history; join refuses.
    Unrelated,
}
