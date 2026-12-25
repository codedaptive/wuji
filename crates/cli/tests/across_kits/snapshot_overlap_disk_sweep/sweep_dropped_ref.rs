// codechi:test zit
use super::fixture::{app, ref_at, saved, World};
use crate::{json::{self, Value}, support::write};
use wuji_api::GitRepo;

#[test]
fn sweep_dropped_ref_only_when_explicitly_named() {
    let w = World::new();
    let request = w.request("core", "discard");
    write(&request, "src/file", b"unjoined work\n");
    saved(&w, &request, "Save unjoined work");
    let tip = ref_at(&w, "refs/heads/req/core/discard").unwrap();
    assert_ne!(Some(tip.clone()), ref_at(&w, "refs/heads/zone/core"));
    let dropped = app(&w, &["folder", "remove", request.to_str().unwrap(), "--drop"], 0, "dropped");
    let fields = dropped.object("dropped");
    let Value::Text(branch) = &fields.iter().find(|(key, _)| key == "branch").unwrap().1 else {
        panic!("drop must keep its unjoined branch")
    };
    assert!(branch.starts_with("refs/wuji/dropped/core/discard/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(ref_at(&w, branch), Some(tip.clone()));
    let out = w.s.f.command(w.s.f.git.repo(), &["--json", "--actor", "snapshot-overlap-disk-sweep", "sweep"]).output().unwrap();
    let plain = json::read(out, "sweep", 0);
    assert!(!plain.strings("deleted").contains(branch));
    assert_eq!(ref_at(&w, branch), Some(tip));
    let explicit = app(&w, &["sweep", "--ref", branch], 0, "swept");
    assert!(explicit.strings("deleted").contains(branch));
    assert_eq!(ref_at(&w, branch), None);
}

#[test]
fn force_remove_keeps_branch_and_unsaved_snapshot_until_explicit_sweep() {
    let w = World::new();
    let request = w.request("core", "force-task");
    write(&request, "src/file", b"saved work\n");
    saved(&w, &request, "Save unjoined work");
    let tip = ref_at(&w, "refs/heads/req/core/force-task").unwrap();
    assert_ne!(Some(tip.clone()), ref_at(&w, "refs/heads/zone/core"));
    write(&request, "src/file", b"unsaved work\n");

    let removed = app(&w, &["folder", "remove", request.to_str().unwrap(), "--force"], 0, "removed");
    let fields = removed.object("dropped");
    assert_eq!(fields.len(), 3);
    let field = |name: &str| match &fields.iter().find(|(key, _)| key == name).unwrap().1 {
        Value::Text(value) => value.as_str(), other => panic!("{name}: {other:?}"),
    };
    let root = field("ref");
    let branch = field("branch");
    let snapshot = field("snapshot");
    assert!(root.starts_with("refs/wuji/dropped/core/force-task/"));
    assert!(!root.ends_with('/'));
    assert_eq!(branch, format!("{root}/branch"));
    assert!(snapshot.starts_with(&format!("{root}/")));
    assert_eq!(ref_at(&w, branch), Some(tip));
    assert!(ref_at(&w, snapshot).is_some());
    assert_eq!(crate::support::raw(&w.s.f.git, &["show", &format!("{snapshot}:src/file")]), b"unsaved work\n");
    assert!(!request.exists());
    assert_eq!(ref_at(&w, "refs/heads/req/core/force-task"), None);

    let sweep = w.s.f.command(w.s.f.git.repo(), &["--json", "--actor", "snapshot-overlap-disk-sweep", "sweep"]).output().unwrap();
    let plain = json::read(sweep, "sweep", 0);
    assert!(!plain.strings("deleted").contains(&branch.to_string()));
    assert!(!plain.strings("deleted").contains(&snapshot.to_string()));
    assert!(ref_at(&w, branch).is_some());
    assert!(ref_at(&w, snapshot).is_some());
    let explicit = app(&w, &["sweep", "--ref", branch], 0, "swept");
    assert!(explicit.strings("deleted").contains(&branch.to_string()));
    assert_eq!(ref_at(&w, branch), None);
    assert!(ref_at(&w, snapshot).is_some());
}
