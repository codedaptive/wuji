//! SquashPart: which part of a zone squash_part_with_commit_hooks_settling squashes. A declaration only;
//! taken_commits_tests exercises both variants, and tests/squash_part_zit through
//! squash_part_with_commit_hooks_settling.

/// Fix: the squash that is out, with the commits of the fix's `request` put beside its source. Without: the zone's
/// work less the commits of `requests` (never empty), the requests held back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashPart {
    Fix { request: String },
    Without { requests: Vec<String> },
}
