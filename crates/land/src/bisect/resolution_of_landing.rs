//! Reading the resolution a landing was made with, from the op log's records.
//! Covered by resolution_of_landing_tests.

use gitio::Oid;
use oplog::{OpPhase, ValuedRecord};

/// The commit the newest done `land` op whose last move ends at `commit` records as its `resolution` value.
///
/// `records` are in file order, so they are walked newest first. Only that newest matching op decides: a value
/// named "resolution" that is absent or not an object id answers None, even when an older op for the same
/// commit holds one. No such op answers None.
pub(crate) fn resolution_of_landing(records: &[ValuedRecord], commit: &Oid) -> Option<Oid> {
    let landing = records.iter().rev().find(|valued| {
        valued.record.kind == "land"
            && valued.record.phase == OpPhase::Done
            && valued.record.moves.last().is_some_and(|last| last.new == *commit)
    })?;
    landing
        .values
        .iter()
        .find(|(name, _)| name == "resolution")
        .and_then(|(_, value)| Oid::parse(value).ok())
}
