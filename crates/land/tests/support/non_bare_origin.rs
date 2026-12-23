use crate::guarded_origin_support::guarded_origin;
use crate::plain_git::plain;
use gitio::{Git, Oid};
use testkit::TestRepo;

pub fn non_bare_origin(clone: &Git, base: &Oid, config: &str) -> (TestRepo, Git) {
    let repo = TestRepo::new().unwrap();
    plain(&repo.path, &["fetch", clone.repo.to_str().unwrap(), base.as_str()], &[]);
    plain(&repo.path, &["checkout", "-B", "main", base.as_str()], &[]);
    plain(&repo.path, &["config", "receive.denyCurrentBranch", "updateInstead"], &[]);
    plain(&clone.repo, &["remote", "set-url", "origin", repo.path.to_str().unwrap()], &[]);
    let git = Git::new(&repo.path);
    guarded_origin(&git, config);
    (repo, git)
}
