use gitio::Git;
use testkit::{raw_git, RawGitOpts, TestRepo};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate};

pub const ZONE: &str = "refs/heads/zone/core";

pub struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub origin: Oid,
    pub conflict: Oid,
    pub partner: Oid,
    pub bridge: Oid,
    pub tip: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        let base_tree = tree(&git, &[("a.txt", "base\n")]);
        let base = git.commit_tree(&base_tree, &[], "base\n", None, None).unwrap();
        let published_tree = tree(&git, &[("a.txt", "base\n"), ("published.txt", "published\n")]);
        let source = git.commit_tree(&published_tree, std::slice::from_ref(&base), "published source\n", None, None).unwrap();
        let conflict_tree = tree(&git, &[("a.txt", "zone\n"), ("published.txt", "published\n")]);
        let conflict = git.commit_tree(&conflict_tree, std::slice::from_ref(&source), "conflicting zone work\n", None, None).unwrap();
        let partner_tree = tree(&git, &[("a.txt", "base\n"), ("partner.txt", "partner only\n")]);
        let partner = git.commit_tree(&partner_tree, std::slice::from_ref(&base), "partner work\n", None, None).unwrap();
        let bridge = git.commit_tree(&conflict_tree, &[conflict.clone(), partner.clone()], "bridge\n", None, None).unwrap();
        let tail_tree = tree(&git, &[("a.txt", "zone\n"), ("published.txt", "published\n"), ("tail.txt", "later work\n")]);
        let tip = git.commit_tree(&tail_tree, std::slice::from_ref(&bridge), "later zone work\n", None, None).unwrap();
        let origin_tree = tree(&git, &[("a.txt", "origin\n"), ("published.txt", "published\n")]);
        let message = format!("published squash\n\nWuji-Zone: core\nWuji-Squash-Of: {source}\n");
        let origin = git.commit_tree(&origin_tree, &[base], &message, None, None).unwrap();
        let updates = [(ZONE, &tip), ("refs/heads/main", &origin), ("refs/heads/integration", &origin)]
            .map(|(name, id)| RefUpdate { refname: name.into(), new: id.clone(), old: None });
        git.update_refs(&updates).unwrap();
        raw_git(&repo.path, &["symbolic-ref", "HEAD", ZONE], &RawGitOpts::default());
        raw_git(&repo.path, &["read-tree", tip.as_str()], &RawGitOpts::default());
        raw_git(&repo.path, &["checkout-index", "-a"], &RawGitOpts::default());
        Self { repo, git, origin, conflict, partner, bridge, tip }
    }
}

fn tree(git: &Git, files: &[(&str, &str)]) -> Oid {
    let entries = files.iter().map(|(name, bytes)| ((*name).into(), git.write_blob(bytes.as_bytes()).unwrap())).collect::<Vec<_>>();
    git.tree_of_files(&entries).unwrap()
}

pub fn bytes(git: &Git, tree: &Oid, path: &str) -> Vec<u8> {
    let blob = git.tree_entry(tree, path.as_ref()).unwrap().unwrap();
    git.object_bytes(&[blob]).unwrap().remove(0)
}
