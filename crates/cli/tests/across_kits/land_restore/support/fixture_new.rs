use super::{commit, git_out, tree, Fixture, CHANGE_ID};
use gitio::Git;
use testkit::TestRepo;
use wuji_api::GitRepo;

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap(); let git = Git::new(&repo.path); let at = repo.path.as_path();
        let base_tree = tree(at, b"base\n");
        let base = commit(at, &base_tree, &[], "base\n");
        let source = commit(at, &tree(at, b"zone change\n"), std::slice::from_ref(&base),
            &format!("request change\n\nWuji-Change-Id: {CHANGE_ID}\nWuji-Request: task\nWuji-Zone: core\n"));
        let prior = commit(at, &base_tree, std::slice::from_ref(&base),
            &format!("prior squash\n\nWuji-Change-Id: {CHANGE_ID}\nWuji-Zone: core\nWuji-Squash-Of: {base}\n"));
        for (name, tip) in [("refs/heads/main", &base), ("refs/heads/integration", &base),
            ("refs/heads/zone/core", &source), ("refs/wuji/squash/core", &prior)] {
            git_out(at, &["update-ref", name, tip.as_str()], None);
        }
        git_out(at, &["update-ref", "--no-deref", "HEAD", base.as_str()], None);
        let common = git.common_dir().unwrap(); Self { git, common, source, _repo: repo }
    }
}
