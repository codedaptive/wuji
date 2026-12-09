//! check_attr_source: refuse a merge whose attribute source commit does not exist.
//! Why: squash, would_merge_settling and make_landing_target read merge attributes with `--attr-source=<commit>`. When
//! that names no object, git reads no attributes from it and reports nothing about it, so the merge runs without its
//! rules (a `merge=union` rule in the commit's `.gitattributes` leaves its file conflicted where it would merge
//! clean; a rule in info/attributes still applies). A missing attribute source is an error, never a silent run.
//! No unit test: it runs git. tests/squash_zit.rs covers it, in a throwaway repository: every would_merge_settling
//! case and every squash case with something to squash passes through it with an existing tip.

use crate::squash::SquashError;
use gitio::{Git, Oid};

/// Ok when `commit` names a commit; AttrSourceMissing naming it when it does not; a failed git run as Git.
pub(crate) fn check_attr_source(git: &Git, commit: &Oid) -> Result<(), SquashError> {
    match git.rev_parse(commit.as_str()).map_err(SquashError::Git)? {
        Some(_) => Ok(()),
        None => Err(SquashError::AttrSourceMissing { commit: commit.clone() }),
    }
}
