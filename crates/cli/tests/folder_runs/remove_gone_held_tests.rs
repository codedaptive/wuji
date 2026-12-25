// codechi:test rit
use std::fs;
use crate::{json::{self, Value}, set_aside_support::Fixture};
use wuji_api::{GitFolder, GitRefs};

#[test]
fn remove_gone_snapshot_work_is_refused_then_kept_by_drop() {
    let f = Fixture::new(false);
    let branch = "refs/heads/req/core/task";
    let snapshot = wuji_types::snap_ref("core", "task").unwrap();
    let listed = f.git.worktree_list().unwrap().into_iter()
        .find(|w| w.branch.as_deref() == Some(branch)).unwrap().path;
    let tip = f.git.read_ref(branch).unwrap().unwrap();
    fs::write(f.request.join("src/file"), "snapshot-only work\n").unwrap();
    json::check(f.run(&f.request, &["snapshot"]), "snapshot", 0, "snapshotted");
    let saved = f.git.read_ref(&snapshot).unwrap().unwrap();
    assert_eq!(f.git.read_ref(branch).unwrap(), Some(tip.clone()));
    fs::remove_dir_all(&f.request).unwrap();

    let path = f.request.to_str().unwrap();
    let report = json::check(f.run(&f.repo.path, &["folder", "remove", path]), "folder", 3, "refused");
    assert_eq!(report.strings("lines"), &[
        format!("{} is gone, and its last snapshot holds work its branch lacks", listed.display()),
        "nothing changed".into(),
    ]);
    assert_eq!(report.text("owner"), "core/task");
    assert_eq!(report.text("next"), format!("ccwuji folder remove {} --drop --actor <name>", listed.display()));
    assert!(f.git.worktree_list().unwrap().iter().any(|w| w.path == listed && w.branch.as_deref() == Some(branch)));
    assert_eq!(f.git.read_ref(branch).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(&snapshot).unwrap(), Some(saved.clone()));

    let report = json::check(f.run(&f.repo.path, &["folder", "remove", path, "--drop"]), "folder", 0, "dropped");
    let kept = report.object("dropped").iter().find(|(key, _)| key == "snapshot").unwrap();
    let Value::Text(kept_ref) = &kept.1 else { panic!("snapshot was not kept: {kept:?}") };
    assert_eq!(f.git.read_ref(kept_ref).unwrap(), Some(saved));
}
