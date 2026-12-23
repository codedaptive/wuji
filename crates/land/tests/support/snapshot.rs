use crate::plain_git::plain;
use crate::repo_snapshot::RepoSnapshot;
use gitio::Git;

pub fn snapshot(git: &Git) -> RepoSnapshot {
    RepoSnapshot {
        refs: plain(&git.repo, &["for-each-ref"], &[]),
        status: plain(&git.repo, &["--no-optional-locks", "status", "--porcelain"], &[]),
        index: plain(&git.repo, &["ls-files", "--stage"], &[]),
        oplog: std::fs::read(git.common_dir().unwrap().join("wuji/oplog.jsonl")).ok(),
    }
}
