use wuji_api::GitRemote;
use wuji_types::{op_label, GitError, Oid, PushRef};

use super::{push_failure_line, read_back_push, read_push, settle_store, PushVerdict, Pushed, RoundEnd, SettledCopy};
use crate::release::plan::{BranchState, JudgedStore, ReleaseError, ReleaseOutcome, StoreWrite};

pub(crate) fn push_store<G: ?Sized + GitRemote>(
    git: &G,
    op_id: &str,
    remote: &str,
    store: &JudgedStore,
    refs: &[PushRef],
    settled: &mut Vec<SettledCopy>,
) -> Pushed {
    let before: Vec<Option<Oid>> = store.copies.iter().map(|copy| copy.found.clone()).collect();
    let outcomes = match git.push_labelled(remote, refs, Some(&op_label(op_id)), true) {
        Ok(outcomes) => outcomes,
        Err(error) => return read_back_push(git, remote, store, refs, &before, push_failure_line(&error), settled),
    };
    let end = match read_push(refs, &outcomes) {
        PushVerdict::Done { created } => {
            settle_store(store, settled, |refname| {
                if created.iter().any(|made| made == refname) {
                    BranchState::Created
                } else {
                    BranchState::Present
                }
            });
            Ok((RoundEnd::Done, StoreWrite::Written))
        }
        PushVerdict::Stale { refname } => Ok((RoundEnd::Stale(refname.clone()), StoreWrite::Stale { refname })),
        PushVerdict::Refused { refname, reason } => {
            let write = StoreWrite::Refused { refname: refname.clone(), reason: reason.clone() };
            Ok((RoundEnd::Stop(ReleaseOutcome::PushRefused { remote: remote.to_string(), refname, reason }), write))
        }
        PushVerdict::AtomicOnly { git_line } => {
            return read_back_push(git, remote, store, refs, &before, git_line, settled);
        }
        PushVerdict::Mismatch => {
            let message = format!("push answered {} outcomes for {} refs", outcomes.len(), refs.len());
            let args = vec!["push".to_string(), remote.to_string()];
            Err(ReleaseError::Git(GitError::refusal(args, message)))
        }
    };
    Pushed { end, seen: Some(before) }
}
