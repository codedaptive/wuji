use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Revision, SeriesRange, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_range_diff_ranges(
    git: &Git,
    base1: &Oid,
    tip1: &Oid,
    base2: &Oid,
    tip2: &Oid,
) -> Result<String, GitError> {
    let range = |base: &Oid, tip: &Oid| SeriesRange {
        base: Revision(base.as_str().to_string()),
        tip: Revision(tip.as_str().to_string()),
    };
    GitVcs::default().series_comparison(&git.repo, range(base1, tip1), range(base2, tip2))
        .map_err(git_error_from_vcs_error)
}
