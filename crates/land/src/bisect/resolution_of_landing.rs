use wuji_types::{GitError, Oid, OpPhase, ValuedRecord};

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
