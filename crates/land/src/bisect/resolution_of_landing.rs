//! Reading the resolution a landing was made with, from the op log's records.
//! Covered by resolution_of_landing_tests.

use gitio::{GitError, Oid};
use oplog::{OpPhase, ValuedRecord};

/// The commit the newest done `land` op whose last move ends at `commit` records as its `resolution` value.
///
/// `records` are in file order, so they are walked newest first. Only that newest matching op decides: no value
/// named "resolution" answers Ok(None), even when an older op for the same commit holds one, and a value that is
/// not a commit id is a GitError refusal naming the op, `commit` and the value. No such op answers Ok(None).
pub(crate) fn resolution_of_landing(records: &[ValuedRecord], commit: &Oid) -> Result<Option<Oid>, GitError> {
    let Some(landing) = records.iter().rev().find(|valued| {
        valued.record.kind == "land"
            && valued.record.phase == OpPhase::Done
            && valued.record.moves.last().is_some_and(|last| last.new == *commit)
    }) else {
        return Ok(None);
    };
    let Some((_, value)) = landing.values.iter().find(|(name, _)| name == "resolution") else {
        return Ok(None);
    };
    Oid::parse(value).map(Some).map_err(|_| {
        GitError::refusal(
            Vec::new(),
            format!(
                "the land op {} that landed {} records a resolution that is not a commit id: {}",
                landing.record.op_id, commit, value
            ),
        )
    })
}
