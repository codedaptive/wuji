use super::oid::oid;
use super::support::Fixture;
use testkit::{raw_git, RawGitOpts};
use wuji_types::Oid;

pub(super) fn commit(f: &Fixture, tree: &Oid, parent: &Oid, message: &str) -> Oid {
    let opts = RawGitOpts {
        stdin: Some(message.as_bytes().to_vec()),
        ..RawGitOpts::default()
    };
    oid(&raw_git(
        &f.repo.path,
        &["commit-tree", tree.as_str(), "-p", parent.as_str()],
        &opts,
    )
    .stdout)
}
