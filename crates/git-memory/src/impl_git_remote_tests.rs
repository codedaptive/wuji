// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitObjects, GitRefs, GitRemote, GitRepo};
use wuji_types::RefUpdate;

fn pair() -> (GitMemory, GitMemory, &'static str) {
    let local = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let path = if cfg!(windows) { r"C:\remote" } else { "/remote" };
    let remote = GitMemory::new(path);
    local.add_remote("origin", &remote);
    (local, remote, path)
}

#[test]
fn ls_remote() {
    let (git, remote, _) = pair();
    let tree = remote.tree_of_files(&[]).unwrap();
    let id = remote.commit_tree(&tree, &[], "root", None, None).unwrap();
    let main = "refs/heads/main";
    let other = "refs/heads/domain";
    remote.update_refs(&[main, other].map(|name| RefUpdate {
        refname: name.into(), old: None, new: id.clone(),
    })).unwrap();
    for (name, patterns, zero, expected) in [
        ("origin", vec![], false, Ok(vec!["HEAD", other, main])),
        ("origin", vec!["main".into()], false, Ok(vec![main])),
        ("origin", vec!["missing".into()], false, Ok(vec![])),
        ("unknown", vec![], false, Err(Some(128))),
        ("origin", vec![], true, Ok(vec![other, main])),
    ] {
        if zero {
            remote.zero_head(remote.repo()).unwrap();
        }
        let refs = expected.map(|names| names.into_iter().map(|n| (id.clone(), n.to_string())).collect());
        assert_eq!(git.ls_remote(name, &patterns).map_err(|e| e.code), refs, "{name} {patterns:?} zero HEAD: {zero}");
    }
}

#[test]
fn remote_push_urls() {
    let (git, _, path) = pair();
    for (name, expected) in [("origin", Ok(vec![path.to_string()])), ("unknown", Err(Some(2)))] {
        assert_eq!(git.remote_push_urls(name).map_err(|e| e.code), expected, "{name}");
    }
}
