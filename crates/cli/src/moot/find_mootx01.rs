//! find_mootx01: the mootx01 program on PATH, found as git is (SPEC-cli 01, "The MOOT-aware mode").
//! No unit test: it reads the process's PATH and PATHEXT and the filesystem; mootx01_candidates_tests covers the
//! order tried, and the integration target crates/cli/tests/moot_runs covers it with a fake mootx01 on PATH.

use std::path::PathBuf;

use super::mootx01_candidates;

/// The first of mootx01_candidates(PATH, PATHEXT) that is a file; None when none is.
pub fn find_mootx01() -> Option<PathBuf> {
    let path = std::env::var_os("PATH");
    let pathext = std::env::var_os("PATHEXT");
    mootx01_candidates(path.as_deref(), pathext.as_deref(), cfg!(windows))
        .into_iter()
        .find(|candidate| candidate.is_file())
}
