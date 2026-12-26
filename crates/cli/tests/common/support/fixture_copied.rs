use super::{main_config, Fixture, OwnDir};
use gitio::Git;
use wuji_api::{GitRefs, GitRepo};

impl Fixture {
    pub(crate) fn copied(copy: OwnDir) -> Self {
        let root = copy.0.clone();
        let git = Git::new(root.join("main"));
        Self {
            common: git.common_dir().unwrap(), base: git.read_ref("refs/heads/main").unwrap().unwrap(),
            request: root.join("request"), zone: root.join("zone"), init_args: main_config(),
            root, git, _owned: copy, tmp: OwnDir::new(),
        }
    }
}
