//! squash_commit: a zone's changes from `base` to a source commit merged onto origin, its receipt paths settled to
//! origin's side, and committed through the hooks, with the repeat check, before any ref or op.
//! No unit test: it runs git and the hooks; squash_requests_tests, squash_message_tests, choose_change_id_tests
//! and same_squash_tests cover its decisions, and hooked_message_reads_back_tests its read-back. In a throwaway
//! repository, squash_with_commit_hooks_settling makes every squash commit here, covered by
//! tests/squash_zit/squash_cases.rs, message_cases.rs, resquash.rs, receipt_cases.rs
//! (squash_settles_receipts_to_origin) and tests/squash_zit/commit_hook_cases.rs:
//! a_commit_msg_edit_is_committed_and_a_repeat_is_same, a_refusing_pre_commit_refuses_a_repeat_that_would_be_same
//! and nothing_and_conflicted_run_no_hooks.

use crate::squash::{
    check_attr_source, compose_squash, git_error_from_join, hooked_squash_commit, same_squash,
    HookedCommitSquashError, NewSquash, Squash, SquashAnswer, SquashDraft, SquashError, SquashStep,
};
use gitio::{Git, MergeTreeOutcome, Oid};
use join::{settle_receipts, Receipts, Settled};

/// `source` at `base`: Answered(Nothing), nothing settled. Otherwise the changes from `base` to `source` are merged
/// onto `origin`, with `origin` as the attribute source (checked to exist first), and settle_receipts takes each
/// conflicted path `receipts` matches from origin's side first; `settled` names those paths. The settled merge
/// decides the rest. Conflicted: Answered(Conflicted) with the files left and nothing written but git's tree
/// objects. Clean: compose_squash composes the message (`message` leading it) and hooked_squash_commit commits the
/// merged tree on `origin` (its Refused and Unreadable pass through). The commit at `zone`'s squash ref with the same
/// tree, parent and hooked message is Answered(Same) with that commit, the hooked commit left unreachable.
/// Otherwise New: the hooked commit, the squash ref and the commit at it. No ref moves and no op is written. A
/// settle refusal is SquashError::Git (git_error_from_join); every other refusal is a SquashError, as Squash.
pub(crate) fn squash_commit(
    git: &Git,
    zone: &str,
    origin: &Oid,
    source: Oid,
    base: &Oid,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashStep>, HookedCommitSquashError> {
    if &source == base {
        let answer = SquashStep::Answered(SquashAnswer::Nothing { source });
        return Ok(Settled { answer, settled: Vec::new() });
    }
    check_attr_source(git, origin)?;
    let outcome = git.merge_tree(origin, Some(base), origin, &source).map_err(SquashError::Git)?;
    let Settled { answer: outcome, settled } =
        settle_receipts(git, origin, outcome, receipts).map_err(|e| SquashError::Git(git_error_from_join(e)))?;
    let tree = match outcome {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { files, .. } => {
            let answer = SquashStep::Answered(SquashAnswer::Conflicted { files });
            return Ok(Settled { answer, settled });
        }
    };
    let SquashDraft { refname, prior, change_id, trailers, composed, requests } =
        compose_squash(git, zone, origin, base, &source, message)?;
    let (commit, hooked) = hooked_squash_commit(git, &tree, origin, &composed, &trailers, &requests)?;
    if let Some(prior) = prior.as_ref().filter(|prior| same_squash(&prior.info, &tree, origin, &hooked)) {
        let same = Squash { commit: prior.commit.clone(), change_id, source, requests };
        return Ok(Settled { answer: SquashStep::Answered(SquashAnswer::Same(same)), settled });
    }
    let squash = Squash { commit, change_id, source, requests };
    let answer = SquashStep::New(NewSquash { refname, prior: prior.map(|prior| prior.commit), squash });
    Ok(Settled { answer, settled })
}
