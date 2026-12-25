use wuji_api::{GitObjects, GitRefs, GitRemote, LogOps};
use wuji_types::{ApplyOutcome, OpResult};

use super::{
    ensure_commit, local_moves, merge_store_write, publish_remote, untouched_stores, write_record, ReleaseRun, RoundEnd,
    SettledCopy,
};
use crate::release::plan::{
    BranchState, CopyVerdict, JudgedStore, LineRead, RecordStep, ReleaseError, Seen, StoreWrite,
};

pub(crate) fn write_round<G, L>(
    git: &G,
    log: &L,
    run: &mut ReleaseRun,
    read: &LineRead,
    judged: &[JudgedStore],
    settled: &mut Vec<SettledCopy>,
) -> Result<RoundEnd, ReleaseError>
where
    G: ?Sized + GitObjects + GitRefs + GitRemote,
    L: LogOps,
{
    let earlier = std::mem::take(&mut run.stores);
    let end = write_stores(git, log, run, read, judged, settled)?;
    run.stores = std::mem::take(&mut run.stores).into_iter().map(|later| merge_store_write(&earlier, later)).collect();
    Ok(end)
}

fn write_stores<G, L>(
    git: &G,
    log: &L,
    run: &mut ReleaseRun,
    read: &LineRead,
    judged: &[JudgedStore],
    settled: &mut Vec<SettledCopy>,
) -> Result<RoundEnd, ReleaseError>
where
    G: ?Sized + GitObjects + GitRefs + GitRemote,
    L: LogOps,
{
    run.stores = untouched_stores(&run.remotes, Some(read));
    let record = &read.stores[1];
    for (i, held) in record.ids.iter().enumerate() {
        let Some(id) = held else { continue };
        if judged.iter().any(|store| store.copies[i].verdict == CopyVerdict::Create) {
            let seen = Seen { id, store: &record.store, branch: &judged[0].copies[i].branch };
            if let Err(failure) = ensure_commit(git, run, seen) {
                return Ok(RoundEnd::Stop(failure.outcome()?));
            }
        }
    }
    let local = &judged[0];
    run.stores[0].guarded = guarded(local);
    if let ApplyOutcome::Failed(failed) = write_record(log, run, RecordStep::Write, local_moves(local), None, None)? {
        let refname = match failed.result {
            Some(OpResult::Stale { refname, .. }) => refname,
            _ => failed.moves.first().map(|step| step.refname.clone()).unwrap_or_default(),
        };
        run.stores[0].write = StoreWrite::Stale { refname: refname.clone() };
        return Ok(RoundEnd::Stale(refname));
    }
    for copy in local.copies.iter().filter(|copy| copy.found.is_none()) {
        run.stores[0].write = StoreWrite::Written;
        settled.push(SettledCopy {
            store: local.store.clone(),
            branch: copy.branch.clone(),
            state: BranchState::Created,
            id: copy.reference.clone(),
        });
    }
    for (i, store) in judged[1..].iter().enumerate() {
        if run.stores[i + 1].write == StoreWrite::NothingToWrite {
            continue;
        }
        let guards = guarded(store);
        run.guarded_remote |= !guards.is_empty();
        run.stores[i + 1].guarded = guards;
        let (end, write) = publish_remote(git, log, run, &run.remotes[i], store, settled)?;
        run.stores[i + 1].write = write;
        if end != RoundEnd::Done {
            return Ok(end);
        }
    }
    Ok(RoundEnd::Done)
}

fn guarded(store: &JudgedStore) -> Vec<String> {
    store.copies.iter().filter(|copy| copy.found.is_some()).map(|copy| copy.branch.clone()).collect()
}
