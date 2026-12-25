//! Git::range_diff_ranges: what changed between two commit ranges. It asks ccvcslib's question 45
//! (`series_comparison`) in the repository; the text needs no conversion. No gitio test calls it.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Revision, SeriesRange, Vcs};
use wuji_types::{GitError, Oid};

impl Git {
    /// git's range-diff of `base1..tip1` against `base2..tip2`, for comparing a series remade on a moved base with
    /// the reviewed one, with no colour, as text for a reviewer: bytes that are not UTF-8 show as U+FFFD.
    pub fn range_diff_ranges(
        &self,
        base1: &Oid,
        tip1: &Oid,
        base2: &Oid,
        tip2: &Oid,
    ) -> Result<String, GitError> {
        let range = |base: &Oid, tip: &Oid| SeriesRange {
            base: Revision(base.as_str().to_string()),
            tip: Revision(tip.as_str().to_string()),
        };
        GitVcs::default().series_comparison(&self.repo, range(base1, tip1), range(base2, tip2))
            .map_err(git_error_from_vcs_error)
    }
}
