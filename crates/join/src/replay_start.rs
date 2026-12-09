//! replay_start: where a join's replay range starts, from the fork and the folder record's base.
//! replay_start_tests covers each rule.

use gitio::Oid;

/// The replay range is the request's own commits: it starts at the later of `base` (the folder record's base) and
/// `fork` (merge_base of the zone tip and the request tip). The base is chosen when there is one, it is an ancestor
/// of the request tip (`base_in_request`) and the fork is an ancestor of it (`fork_below_base`); otherwise the fork,
/// so a base not in the request (a branch made by hand) falls back to the fork alone.
pub(crate) fn replay_start(fork: &Oid, base: Option<&Oid>, base_in_request: bool, fork_below_base: bool) -> Oid {
    match base {
        Some(base) if base_in_request && fork_below_base => base.clone(),
        _ => fork.clone(),
    }
}
