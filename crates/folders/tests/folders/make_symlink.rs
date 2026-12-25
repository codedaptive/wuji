// codechi:test zit
use crate::support::{folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_request_folder_waiting, make_zone_folder_waiting};
use wuji_types::{FolderError, FolderKind, FolderRecord, FsEntryKind};
use wuji_api::{FileSystem, GitFolder, GitRefs, LogOps};

fn make_at_a_symlinked_path_refuses_every_link(target_exists: bool, nonempty: bool) {
    let f = Fixture::new();
    let path = f.top.join("candidate");
    let target = f.top.join("target");
    if target_exists { f.files.create_dir_all(&target).unwrap(); }
    if nonempty { write(&f, &target, "file", b"content"); }
    f.files.make_link(&target, &path);
    let before = f.log.read_op_log().unwrap().records.len();
    let actual = make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT);
    assert!(matches!(&actual, Err(FolderError::NotAFolder { path: p, reason }) if p == &path && reason == "a link is at this path"), "{actual:?}");
    assert_eq!(f.git.read_ref("refs/heads/zone/red").unwrap(), None);
    assert_eq!(f.log.read_op_log().unwrap().records.len(), before);
    assert!(!f.git.worktree_list().unwrap().iter().any(|w| w.path == path));
    assert_eq!(f.files.entry(&path).unwrap().unwrap().kind, FsEntryKind::Link);
    if target_exists {
        let names = f.files.list(&target).unwrap().unwrap();
        assert_eq!(names.len(), usize::from(nonempty));
        if nonempty { assert_eq!(f.files.read(&target.join("file")).unwrap().unwrap(), b"content"); }
    } else {
        assert!(f.files.entry(&target).unwrap().is_none());
    }
}

macro_rules! link_rows {
    ($($name:ident: $exists:expr, $nonempty:expr;)*) => {$ (
        #[test]
        fn $name() { make_at_a_symlinked_path_refuses_every_link($exists, $nonempty); }
    )*};
}
link_rows! {
    ff_fs_make_dangling: false, false;
    ff_fs_make_empty_target: true, false;
    ff_fs_make_nonempty_target: true, true;
}

#[test]
fn ff_fs_make_plain_empty_folder() {
    let f = Fixture::new();
    let path = f.top.join("candidate");
    f.files.create_dir_all(&path).unwrap();
    let actual = make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    assert_eq!(actual, FolderRecord {
        kind: FolderKind::Zone, zone: "red".into(), request: None, base: f.head.clone(),
        work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: None,
    });
}

#[test]
fn ff_fs_make_request_at_link() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("candidate");
    let target = f.top.join("target");
    f.files.create_dir_all(&target).unwrap();
    f.files.make_link(&target, &path);
    let before = f.log.read_op_log().unwrap().records.len();
    let actual = make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT);
    assert!(matches!(&actual, Err(FolderError::NotAFolder { path: p, reason }) if p == &path && reason == "a link is at this path"), "{actual:?}");
    assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), None);
    assert_eq!(f.log.read_op_log().unwrap().records.len(), before);
    assert!(!f.git.worktree_list().unwrap().iter().any(|w| w.path == path));
    assert_eq!(f.files.entry(&path).unwrap().unwrap().kind, FsEntryKind::Link);
    assert!(f.files.list(&target).unwrap().unwrap().is_empty());
}
