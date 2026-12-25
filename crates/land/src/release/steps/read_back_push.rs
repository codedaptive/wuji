use wuji_api::GitRemote;
use wuji_types::{Oid, PushRef};

use super::{after_failed_push, settle_store, AfterPush, Pushed, RemoteFailure, RoundEnd, SettledCopy};
use crate::release::plan::{BranchState, JudgedStore, ReleaseOutcome, StoreWrite};

pub(crate) fn read_back_push<G: ?Sized + GitRemote>(
    git: &G,
    remote: &str,
    store: &JudgedStore,
    refs: &[PushRef],
    before: &[Option<Oid>],
    git_line: String,
    settled: &mut Vec<SettledCopy>,
) -> Pushed {
    let now = match git.ls_remote(remote, &[]) {
        Ok(now) => now,
        Err(error) => {
            let outcome = RemoteFailure::from_read(remote, error).outcome();
            let end = outcome.map(|outcome| (RoundEnd::Stop(outcome), StoreWrite::Failed { git_line }));
            return Pushed { end, seen: None };
        }
    };
    let end = match after_failed_push(refs, before, &now) {
        AfterPush::AsBefore => {
            let write = StoreWrite::Failed { git_line: git_line.clone() };
            (RoundEnd::Stop(ReleaseOutcome::PushFailed { remote: remote.to_string(), git_line }), write)
        }
        AfterPush::AllSent => {
            settle_store(store, settled, |_| BranchState::Present);
            (RoundEnd::Done, StoreWrite::Written)
        }
        AfterPush::Changed { refname } => (RoundEnd::Stale(refname.clone()), StoreWrite::Stale { refname }),
    };
    let seen = refs
        .iter()
        .map(|sent| now.iter().find(|(_, name)| *name == sent.refname).map(|(id, _)| id.clone()))
        .collect();
    Pushed { end: Ok(end), seen: Some(seen) }
}
