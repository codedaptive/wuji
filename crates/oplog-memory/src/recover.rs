use crate::LogMemory;
use std::collections::HashSet;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{OpPhase, OpRecord, OpResult, OplogError, RefMove};

pub(crate) fn recover<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<Vec<OpRecord>, OplogError> {
    log.check_failure("recover")?;
    let open = {
        let state = log.lock();
        let mut seen = HashSet::new();
        state.records.iter().rev().filter(|entry| {
            seen.insert(&entry.record.op_id) && entry.record.phase == OpPhase::Intent
        }).cloned().collect::<Vec<_>>()
    };
    open.into_iter().rev().map(|entry| {
        let result = observed(log.git, &entry.record.moves)?;
        Ok(log.close(entry, result))
    }).collect()
}

fn observed(git: &(impl GitRefs + ?Sized), moves: &[RefMove]) -> Result<OpResult, OplogError> {
    let mut refs = Vec::new();
    let mut moved = true;
    for m in moves {
        let new = (!m.new.is_zero()).then_some(&m.new);
        if m.old.as_ref() == new {
            continue;
        }
        let actual = git.read_ref(&m.refname).map_err(OplogError::Git)?;
        moved &= actual.as_ref() == new;
        refs.push((m.refname.clone(), actual));
    }
    Ok(if moved { OpResult::Moved } else { OpResult::NotMoved { refs } })
}
