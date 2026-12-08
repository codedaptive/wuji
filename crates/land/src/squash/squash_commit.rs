//! squash_commit: a zone's changes from `base` to a source commit merged onto origin and committed through the
//! hooks, with the repeat check, before any ref or op.
//! No unit test: it runs git and the hooks; squash_requests_tests, squash_message_tests, choose_change_id_tests
//! and same_squash_tests cover its decisions, and hooked_message_reads_back_tests its read-back. In a throwaway
//! repository, squash_with_commit_hooks makes every squash commit here, covered by
//! tests/squash_zit/squash_cases.rs, message_cases.rs, resquash.rs and tests/squash_zit/commit_hook_cases.rs:
//! a_commit_msg_edit_is_committed_and_a_repeat_is_same, a_refusing_pre_commit_refuses_a_repeat_that_would_be_same
//! and nothing_and_conflicted_run_no_hooks.

use crate::squash::{
    check_attr_source, compose_squash, hooked_squash_commit, same_squash, HookedCommitSquashError, NewSquash,
    Squash, SquashAnswer, SquashDraft, SquashError, SquashStep,
};
use gitio::{Git, MergeTreeOutcome, Oid};

/// `source` at `base`: Answered(Nothing). Otherwise the changes from `base` to `source` are merged onto `origin`,
/// with `origin` as the attribute source (checked to exist first): conflicted, Answered(Conflicted) with the files
/// and nothing written but git's tree objects. Clean: compose_squash composes the message (`message` leading it)
/// and hooked_squash_commit commits the merged tree on `origin` (its Refused and Unreadable pass through). The
/// commit at `zone`'s squash ref with the same tree, parent and hooked message is Answered(Same) with that commit,
/// the hooked commit left unreachable. Otherwise New: the hooked commit, the squash ref and the commit at it. No
/// ref moves and no op is written. Every other refusal is a SquashError, as Squash.
pub(crate) fn squash_commit(
    git: &Git,
    zone: &str,
    origin: &Oid,
    source: Oid,
    base: &Oid,
    message: Option<&str>,
) -> Result<SquashStep, HookedCommitSquashError> {
    if &source == base {
        return Ok(SquashStep::Answered(SquashAnswer::Nothing { source }));
    }
    check_attr_source(git, origin)?;
    let tree = match git.merge_tree(origin, Some(base), origin, &source).map_err(SquashError::Git)? {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { files, .. } => {
            return Ok(SquashStep::Answered(SquashAnswer::Conflicted { files }))
        }
    };
    let SquashDraft { refname, prior, change_id, trailers, composed, requests } =
        compose_squash(git, zone, origin, base, &source, message)?;
    let (commit, hooked) = hooked_squash_commit(git, &tree, origin, &composed, &trailers, &requests)?;
    if let Some(prior) = prior.as_ref().filter(|prior| same_squash(&prior.info, &tree, origin, &hooked)) {
        let same = Squash { commit: prior.commit.clone(), change_id, source, requests };
        return Ok(SquashStep::Answered(SquashAnswer::Same(same)));
    }
    let squash = Squash { commit, change_id, source, requests };
    Ok(SquashStep::New(NewSquash { refname, prior: prior.map(|prior| prior.commit), squash }))
}
