// codechi:test zit
use crate::support::{folder_log, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_zone_folder_waiting, FolderError, FolderKind, FolderRecord};
use wuji_api::FileSystem;

#[test]
fn make_at_a_symlinked_path_refuses_only_a_non_empty_target() {
    for (name, target_exists, nonempty, linked) in [
        ("dangling symlink", false, false, true),
        ("symlink to empty folder", true, false, true),
        ("symlink to non-empty folder", true, true, true),
        ("plain empty folder", true, false, false),
    ] {
        let f = Fixture::new();
        let path = f.top.join("candidate");
        let target = if linked { f.top.join("target") } else { path.clone() };
        if target_exists { f.files.create_dir_all(&target).unwrap(); }
        if nonempty { write(&f, &target, "file", b"content"); }
        if linked { f.files.make_link(&target, &path); }
        let actual = make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT);
        match name {
            "dangling symlink" | "symlink to empty folder" => assert!(matches!(&actual, Err(FolderError::Git(error)) if error.stderr.contains("already exists")), "{name}: {actual:?}"),
            "symlink to non-empty folder" => assert!(matches!(&actual, Err(FolderError::NotAFolder { path: p, reason }) if p == &path && reason == "exists and is not a worktree"), "{name}: {actual:?}"),
            _ => assert_eq!(actual.unwrap(), FolderRecord {
                kind: FolderKind::Zone, zone: "red".into(), request: None, base: f.head.clone(),
                work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: None,
            }, "{name}"),
        }
    }
}
