// codechi:test rit
use super::fixture::*;
use crate::{json::{self, Value}, support::{raw, write}};
use std::{fs, path::{Path, PathBuf}};
use wuji_api::{GitFolder, GitRepo};

struct SweepRequest { path: PathBuf, listed: PathBuf, admin: PathBuf, branch: String, snapshot: String }

fn sweep_request(w: &World, name: &str, parent: &Path) -> SweepRequest {
    let path = parent.join(format!("sweep-{name}"));
    app(w, &["folder", "request", "core", name, path.to_str().unwrap(), "--paths", "src", "sub"], 0, "made");
    let branch = format!("refs/heads/req/core/{name}");
    let snapshot = format!("refs/wuji/snap/core/{name}");
    assert_eq!(ref_at(w, &branch), ref_at(w, "refs/heads/zone/core"));
    raw(&w.s.f.git, &["update-ref", &snapshot, w.s.f.base.as_str()]);
    let listed = wuji_types::git_path(&fs::canonicalize(&path).unwrap());
    let admin = w.s.f.git.git_dir(&path).unwrap();
    SweepRequest { path, listed, admin, branch, snapshot }
}

#[test]
fn sweep_gone_snapshot_work_is_held() {
    let w = World::new();
    let folder = sweep_request(&w, "held", &w.s.f.root);
    let tip = ref_at(&w, &folder.branch).unwrap();
    write(&folder.path, "src/file", b"snapshot-only work\n");
    json::check(w.s.f.command(&folder.path, &["--json", "--actor", "harness", "snapshot"]).output().unwrap(), "snapshot", 0, "snapshotted");
    let saved = ref_at(&w, &folder.snapshot).unwrap();
    assert_eq!(ref_at(&w, &folder.branch), Some(tip.clone()));
    fs::remove_dir_all(&folder.path).unwrap();

    let report = json::check(w.s.f.command(w.s.f.git.repo(), &["--json", "--actor", "harness", "sweep"]).output().unwrap(), "sweep", 0, "nothing-to-sweep");
    let why = "its last snapshot holds work its branch lacks";
    assert!(report.strings("lines").contains(&format!("left gone folder {}: {why}", folder.listed.display())));
    assert!(report.strings("lines").contains(&"nothing to sweep".into()));
    assert_eq!(report.items("held"), &[Value::Object(vec![
        ("path".into(), Value::Text(folder.listed.to_string_lossy().into_owned())),
        ("why".into(), Value::Text(why.into())),
    ])]);
    assert!(report.strings("gone").is_empty());
    assert_eq!(report.text("next"), format!("ccwuji folder remove {} --drop --actor <name>", folder.listed.display()));
    assert_eq!(ref_at(&w, &folder.branch), Some(tip));
    assert_eq!(ref_at(&w, &folder.snapshot), Some(saved));
    assert!(w.s.f.git.worktree_list().unwrap().iter().any(|entry|
        entry.path == folder.listed && entry.branch.as_deref() == Some(folder.branch.as_str()) && entry.admin_dir.as_ref() == Some(&folder.admin)));
}
