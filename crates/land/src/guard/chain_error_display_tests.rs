// codechi:test rit
//! ChainError texts: each variant's line, with gitio's text for the Git one.

use std::path::PathBuf;

use gitio::GitError;

use super::ChainError;

#[test]
fn each_variant_reads_as_the_contract_says() {
    let git = GitError { args: vec!["rev-parse".to_string()], code: Some(128), stderr: "bad".to_string() };
    let git_text = format!("git could not read the hooks folder or the worktree top: {git}");
    let cases = [
        (ChainError::Git(git), git_text),
        (
            ChainError::HooksDir { chain: PathBuf::from(".git/hooks"), hooks_dir: PathBuf::from("/r/.git/hooks") },
            "the chain \".git/hooks\" is the hooks folder /r/.git/hooks itself: Wuji's hooks there would run themselves"
                .to_string(),
        ),
    ];
    for (err, want) in cases {
        assert_eq!(err.to_string(), want);
    }
}
