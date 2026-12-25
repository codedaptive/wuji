use std::path::Path;
use testkit::{raw_git, RawGitOpts};

pub fn git_out(repo: &Path, args: &[&str], stdin: Option<&[u8]>) -> Vec<u8> {
    raw_git(repo, args, &RawGitOpts { stdin: stdin.map(<[u8]>::to_vec), ..RawGitOpts::default() }).stdout
}
