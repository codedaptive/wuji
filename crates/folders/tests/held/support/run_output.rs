use gitio::Git;
use std::process::Output;
use testkit::RawGitOpts;

pub fn run_output(git: &Git, args: &[&str]) -> Output {
    let opts = RawGitOpts {
        env: vec![
            ("GIT_AUTHOR_DATE".into(), "2000-01-01T00:00:00 +0000".into()),
            ("GIT_COMMITTER_DATE".into(), "2000-01-02T00:00:00 +0000".into()),
        ],
        ..Default::default()
    };
    testkit::raw_git_output(&git.repo, args, &opts)
}
