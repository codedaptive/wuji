use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{LandRefs, Oid, RefUpdate, ZoneReplayPause, ZoneRequests};

pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn zone(name: &str) -> ZoneRequests {
    ZoneRequests { zone: name.into(), requests: vec![] }
}

pub fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

pub fn set_ref(git: &GitMemory, name: &str, id: &Oid) {
    let old = git.read_ref(name).unwrap();
    git.update_refs(&[RefUpdate { refname: name.into(), new: id.clone(), old }]).unwrap();
}

pub fn setup() -> (GitMemory, Oid, Oid, Oid) {
    let git = GitMemory::new("/repo");
    let base = commit(&git, &[], "base\n");
    let origin = commit(&git, std::slice::from_ref(&base), "origin\n");
    let tip = commit(&git, std::slice::from_ref(&base), "zone work\n");
    set_ref(&git, "refs/heads/main", &origin);
    set_ref(&git, "refs/heads/zone/land", &origin);
    set_ref(&git, "refs/heads/zone/b", &tip);
    (git, base, origin, tip)
}

pub fn bridge_history() -> (GitMemory, Oid, Oid, Oid, Oid, Oid, Oid) {
    let (git, base, origin, first) = setup();
    let partner = commit(&git, std::slice::from_ref(&base), "partner\n");
    let bridge = git.commit_tree(&git.tree_of(&first).unwrap(), &[first.clone(), partner.clone()],
        "bridge\n", None, None).unwrap();
    let tip = commit(&git, std::slice::from_ref(&bridge), "tip\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    (git, base, origin, first, partner, bridge, tip)
}

pub fn publishing_setup() -> (GitMemory, Oid, Oid, Oid, Oid, String) {
    let git = GitMemory::new("/repo");
    let base = commit(&git, &[], "base\n");
    let source = commit(&git, std::slice::from_ref(&base), "source\n");
    let peer = commit(&git, std::slice::from_ref(&base), "peer\n");
    let held = commit(&git, std::slice::from_ref(&peer), "replayed source\n");
    let tip = commit(&git, std::slice::from_ref(&held), "later join\n");
    let squash = commit(&git, &[base], &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
    let origin = commit(&git, &[peer, squash], "publish\n");
    let record = format!("refs/wuji/replayed/land/{source}");
    set_ref(&git, "refs/heads/main", &origin);
    set_ref(&git, "refs/heads/zone/land", &tip);
    set_ref(&git, &record, &held);
    (git, origin, source, held, tip, record)
}

pub fn pause(origin: &Oid, tip: &Oid, tree: &Oid) -> ZoneReplayPause {
    ZoneReplayPause {
        zone: "b".into(), tip: tip.clone(), origin: origin.clone(), commit: tip.clone(),
        replayed_tip: origin.clone(), tree: tree.clone(), files: vec![PathBuf::from("a.txt")],
        resolved: vec![], remaining: vec![], mapped: vec![], deletes: vec![], writes: vec![],
    }
}
