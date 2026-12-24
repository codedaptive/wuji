use std::path::Path;
use testkit::{raw_git, RawGitOpts};

pub fn git_committer(repo: &Path) -> String {
    let output = raw_git(
        repo,
        &["var", "GIT_COMMITTER_IDENT"],
        &RawGitOpts::default(),
    );
    let ident = String::from_utf8(output.stdout)
        .unwrap_or_else(|error| panic!("committer ident is not UTF-8: {error}"));
    let end = ident
        .rfind('>')
        .unwrap_or_else(|| panic!("committer ident without an email: {ident:?}"));
    ident[..=end].to_string()
}
