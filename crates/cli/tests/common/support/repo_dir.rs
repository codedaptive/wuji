use super::OwnDir;
use std::path::PathBuf;
use testkit::TestRepo;

pub struct RepoDir {
    pub path: PathBuf,
    _held: Held,
}

#[allow(dead_code)]
enum Held {
    Test(TestRepo),
    Copied(OwnDir),
}

impl RepoDir {
    pub fn test() -> Self {
        let repo = TestRepo::new().unwrap();
        Self { path: repo.path.clone(), _held: Held::Test(repo) }
    }

    pub fn copied(copy: OwnDir) -> Self {
        Self { path: copy.0.clone(), _held: Held::Copied(copy) }
    }
}
