//! One row of `ccwuji stats`' tokens-saved section: a repository's sums over the period.
//! A bare type; repo_savings_tests says which tests exercise it.

/// `repo`: the repository the lines name, None for the lines whose repo is null or absent (and for the total row);
/// `calls`: the lines counted; `output_tokens` and `baseline_tokens`: their sums; `saved_tokens`: the sum over the
/// lines of the baseline less the output, 0 for a line whose output is above its baseline.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepoSavings {
    pub repo: Option<String>,
    pub calls: u64,
    pub output_tokens: u64,
    pub baseline_tokens: u64,
    pub saved_tokens: u64,
}
