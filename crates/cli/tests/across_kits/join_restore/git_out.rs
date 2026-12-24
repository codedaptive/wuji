use super::support::Fixture;
use testkit::{raw_git, RawGitOpts};

pub(super) fn git_out(f: &Fixture, args: &[&str]) -> Vec<u8> {
    raw_git(&f.repo.path, args, &RawGitOpts::default()).stdout
}
