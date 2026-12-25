// codechi:test zit
use crate::support::{op_records, read_ref, tree_names, write, Fixture};
use snapshot::{save, save_from_snapshot, snapshot_folder};
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{SaveRule, StatusPaths, DEFAULT_SIZE_CAP};

fn assert_trailers(message: &str, id: &str) {
    for expected in [
        format!("Wuji-Change-Id: {id}"),
        "Wuji-Request: request-17".into(),
        "Wuji-Zone: snapshot-zone".into(),
    ] {
        let key = expected.split_once(':').unwrap().0;
        let lines: Vec<_> = message.lines().filter(|line| line.starts_with(&format!("{key}:"))).collect();
        assert_eq!(lines, [expected.as_str()]);
    }
}

#[test]
fn save_first_commit_has_trailers_once_each_and_clean_status() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"first change\n");
    let saved = save(f.git, &f.log, &*f.files, &f.target, "First save", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    let info = f.git.commit_info(&saved.commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.message.lines().next(), Some("First save"));
    assert_trailers(&info.message, saved.change_id.as_ref().unwrap().as_str());
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.commit));
    assert_eq!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
}

#[test]
fn save_leaves_the_extra_folders_out_of_the_saved_tree() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"changed\n");
    write(&f, "gen/out", b"excluded\n");
    write(&f, "gen2/out", b"included\n");
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save exclusions", &["gen".into()], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    assert_eq!(tree_names(&f, &saved.tree), ["gen2/out", "root.txt"]);
    assert_eq!(f.git.commit_info(&saved.commit).unwrap().tree, saved.tree);
}

#[test]
fn save_from_snapshot_uses_the_captured_tree_without_a_new_snapshot() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"captured\n");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let snap_commit = snap.commit.clone();
    let snap_tree = snap.tree.clone();
    write(&f, "later.txt", b"not captured\n");
    let saved = save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &SaveRule::default()).unwrap();
    assert!(saved.outcome.written);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.outcome.commit.clone()));
    let info = f.git.commit_info(&saved.outcome.commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.tree, snap_tree);
    assert_eq!(tree_names(&f, &info.tree), ["root.txt"]);
    assert_eq!(read_ref(&f, &f.refname), Some(snap_commit));
    assert_eq!(op_records(&f).len(), 4);
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { untracked: vec![PathBuf::from("later.txt")], ..StatusPaths::default() }
    );
}
