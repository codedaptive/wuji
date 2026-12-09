//! Why check_chain refused or could not decide.
//! A bare type; chain_error_display_tests checks the HooksDir text, chain_error_source_tests each variant's source.
//! tests/guard_zit/chain.rs runs check_chain on throwaway repositories.

use std::path::PathBuf;

use gitio::GitError;

/// Why check_chain refused or could not decide.
#[derive(Debug)]
pub enum ChainError {
    /// git could not read the hooks folder or the worktree top.
    Git(GitError),
    /// The chain resolves to the hooks folder itself; `chain` as given, `hooks_dir` as hooks_path answered.
    HooksDir { chain: PathBuf, hooks_dir: PathBuf },
}
