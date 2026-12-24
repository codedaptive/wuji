// codechi:test zit
use crate::tree_with_files::tree_with_files;
use git_memory::GitMemory;
use land::{LandRefs, Squash, SquashAnswer};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub const ZONE: &str = "land";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn made(answer: SquashAnswer) -> Squash {
    match answer {
        SquashAnswer::Made(squash) => squash,
        other => panic!("expected Made, got {other:?}"),
    }
}

pub struct Fixture {
    pub git: GitMemory,
    pub base: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let base_blob = git.write_blob(b"base\n").unwrap();
        let file_blob = git.write_blob(b"f\n").unwrap();
        let tree = git.tree_of_files(&[("base".into(), base_blob), ("f".into(), file_blob)]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let fx = Self { git, base };
        fx.set_branch("main", &fx.base);
        fx.set_branch("integration", &fx.base);
        fx
    }

    pub fn commit_on(&self, parent: &Oid, files: &[(&str, &str)], subject: &str, request: Option<&str>) -> Oid {
        let tree = self.git.tree_of(parent).unwrap();
        let blobs = files.iter().map(|(path, value)| {
            (path.to_string(), self.git.write_blob(value.as_bytes()).unwrap())
        }).collect::<Vec<_>>();
        let tree = tree_with_files(&self.git, &tree, &blobs);
        let message = match request {
            Some(request) => format!("{subject}\n\nWuji-Request: {request}\n"),
            None => format!("{subject}\n"),
        };
        self.git.commit_tree(&tree, &[parent.clone()], &message, None, None).unwrap()
    }

    pub fn set_branch(&self, name: &str, commit: &Oid) {
        let refname = format!("refs/heads/{name}");
        let old = self.git.read_ref(&refname).unwrap();
        assert_eq!(self.git.update_refs(&[RefUpdate { refname, new: commit.clone(), old }]).unwrap(), UpdateRefsOutcome::Updated);
    }
}
