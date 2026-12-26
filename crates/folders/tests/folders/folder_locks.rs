// codechi:test zit
use super::attempt_support::{try_ref, Attempts};
use super::maintenance_support::{caller, observe, observe_folder, ACTOR, ORIGIN, Removal};
use crate::support::{commit_paths, folder_log, set_ref, setup, Fixture};
use crate::{FOLDERS_WAIT, NO_WAIT};
use folders::make::read_folder_record;
use folders::{
    make_attempts_waiting, make_request_folder_waiting, make_zone_folder_waiting, move_folder_with_receipts,
    need_records, need_waiting, remake_orphans, set_zone_paths_waiting,
};
use wuji_types::{AttemptsStopped, FolderError, LockError, LockName, LockRecord, LockWait, RemakeStopped};
use std::{cell::RefCell, path::{Path, PathBuf}, rc::Rc, time::Duration};
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo, LogOps};

type Notice = (LockName, LockRecord, bool);

fn holder() -> LockRecord {
    LockRecord { start: None, pid: 42, host: "other-host".into(), key: "folder-lock-test".into(), since: 123 }
}

fn hold(f: &Fixture, id: &str) {
    f.log.hold_lock(&LockName::Folder(id.into()), holder());
}

fn is_held(error: &FolderError) -> bool {
    matches!(error, FolderError::Lock(LockError::Held { holder: actual, .. }) if *actual == holder())
}

fn store_lock_free(f: &Fixture) -> bool {
    f.log.with_lock_waiting(&LockName::Folders, "store-lock-probe", Duration::ZERO, || Ok::<_, ()>(())).is_ok()
}

struct Watch<'a> {
    seen: Rc<RefCell<Vec<Notice>>>,
    notify: Box<dyn Fn(&LockName, &LockRecord) + 'a>,
}

impl<'a> Watch<'a> {
    fn new(f: &'a Fixture) -> Self {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = seen.clone();
        let notify = Box::new(move |name: &LockName, held: &LockRecord| {
            sink.borrow_mut().push((name.clone(), held.clone(), store_lock_free(f)));
        });
        Self { seen, notify }
    }

    fn wait(&self) -> LockWait<'_> {
        LockWait { bound: Duration::from_millis(200), notify: &*self.notify }
    }

    fn notices(&self) -> Vec<Notice> {
        self.seen.borrow().clone()
    }
}

fn request(f: &Fixture, name: &str, branch: &str) -> PathBuf {
    let path = f.top.join(name);
    make_request_folder_waiting(&setup(f, &path), folder_log!(f), "red", branch, &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    path
}

fn zone_folder(f: &Fixture, name: &str) -> PathBuf {
    let path = f.top.join(name);
    make_zone_folder_waiting(&setup(f, &path), folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    path
}

#[test]
fn make_releases_store_lock_before_folder_fill() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let a = f.top.join("A");
    let b = f.top.join("B");
    hold(&f, "A");
    let watch = Watch::new(&f);
    let error = make_request_folder_waiting(&setup(&f, &a), folder_log!(f), "red", "one", &["kit/zone".into()], watch.wait()).unwrap_err();
    assert!(is_held(&error), "{error:?}");
    assert_eq!(watch.notices(), vec![(LockName::Folder("A".into()), holder(), true)]);
    let admin = f.git.git_dir(&a).unwrap();
    assert_eq!(admin.file_name().unwrap(), "A");
    assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), Some(f.head.clone()));
    assert!(read_folder_record(&*f.files, &admin).unwrap().is_some());
    assert!(f.files.entry(&a.join("kit/zone/file")).unwrap().is_none());
    make_request_folder_waiting(&setup(&f, &b), folder_log!(f), "red", "two", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(f.files.read(&b.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert!(f.files.entry(&a.join("kit/zone/file")).unwrap().is_none());
}

#[derive(Clone, Copy, Debug)]
enum Make { Zone, Request, Explicit }

fn make_with_wait(f: &Fixture, path: &Path, kind: Make, wait: LockWait<'_>) -> Result<wuji_types::FolderRecord, FolderError> {
    let s = setup(f, path);
    let paths = ["kit/zone".into()];
    match kind {
        Make::Zone => make_zone_folder_waiting(&s, folder_log!(f), "red", &paths, Some(&f.head), wait),
        Make::Request => make_request_folder_waiting(&s, folder_log!(f), "red", "one", &paths, wait),
        Make::Explicit => folders::make_request_folder_on_waiting(
            &s, folder_log!(f), "red", "one", &paths,
            &wuji_types::RecordedBase { base: f.head.clone(), partners: vec![] }, wait,
        ),
    }
}

#[test]
fn make_notifies_once_per_held_lock_and_stops_at_that_step() {
    for (kind, branch) in [(Make::Zone, "refs/heads/zone/red"), (Make::Explicit, "refs/heads/req/red/one")] {
        for lock in [LockName::Folders, LockName::Folder("A".into())] {
            let f = Fixture::new();
            if matches!(kind, Make::Explicit) { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
            let path = f.top.join("A");
            f.log.hold_lock(&lock, holder());
            let watch = Watch::new(&f);
            let error = make_with_wait(&f, &path, kind, watch.wait()).unwrap_err();
            assert!(is_held(&error), "{kind:?} {lock:?}: {error:?}");
            let checkout = lock != LockName::Folders;
            assert_eq!(watch.notices(), vec![(lock, holder(), checkout)], "{kind:?}");
            if checkout {
                assert_eq!(f.git.read_ref(branch).unwrap(), Some(f.head.clone()));
                let admin = f.git.git_dir(&path).unwrap();
                let record = read_folder_record(&*f.files, &admin).unwrap().unwrap();
                assert_eq!(record.base, f.head);
                assert_eq!(record.work_order_paths, ["kit/zone"]);
                assert!(f.files.list(&path).unwrap().unwrap().is_empty());
            } else {
                assert_eq!(f.git.read_ref(branch).unwrap(), None);
                assert!(f.files.entry(&path).unwrap().is_none());
                assert!(super::maintenance_support::records(&f).is_empty());
            }
        }
    }
}

#[test]
fn make_refuses_a_record_lost_before_checkout_without_filling() {
    for kind in [Make::Zone, Make::Request, Make::Explicit] {
        let f = Fixture::new();
        if !matches!(kind, Make::Zone) { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
        let path = f.top.join("A");
        let record = folders::record::record_path(&f.common.join("worktrees/A"));
        f.files.vanish_before_read(&record, 1);
        let result = make_with_wait(&f, &path, kind, FOLDERS_WAIT);
        assert!(matches!(&result, Err(FolderError::RemovedMeanwhile { folder }) if folder == &path), "{kind:?}: {result:?}");
        assert_eq!(f.files.read(&record).unwrap(), None);
        assert!(f.files.list(&path).unwrap().unwrap().is_empty(), "{kind:?}");
        assert!(!f.git.is_sparse(&path).unwrap(), "{kind:?}");
    }
}

#[test]
fn need_on_another_folder_completes_while_a_is_locked() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    request(&f, "A", "one");
    let b = request(&f, "B", "two");
    hold(&f, "A");
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &b, &["needed".into()], "test", NO_WAIT).unwrap();
    assert_eq!(result.record.needed_paths, ["needed"]);
    assert_eq!(f.files.read(&b.join("needed/file")).unwrap().unwrap(), b"needed\n");
}

#[test]
fn remove_waits_for_the_folder_lock_while_the_caller_holds_the_store_lock() {
    let m = Removal::new();
    hold(&m.f, "removable");
    let before = observe(&m);
    let watch = Watch::new(&m.f);
    let error = caller(&m.f, || {
        folders::remove_set_aside(m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, true, &[], None, &|_: &Path| false, Some(ORIGIN), ACTOR, watch.wait())
    }).err().unwrap();
    assert!(is_held(&error), "{error:?}");
    assert_eq!(watch.notices(), vec![(LockName::Folder("removable".into()), holder(), false)]);
    assert_eq!(observe(&m), before);
}

#[test]
fn need_with_its_record_removed_before_the_locked_checkout_is_removed_meanwhile_and_leaves_cone_index_and_files() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let a = request(&f, "A", "one");
    let admin = f.git.git_dir(&a).unwrap();
    let files = || f.files.tree().into_iter().filter(|(path, _)| path.starts_with(&a)).collect::<Vec<_>>();
    let before = files();
    let cone = f.git.sparse_list(&a).unwrap();
    let index = f.git.index_tree(&a).unwrap();
    let log = super::maintenance_support::records(&f);
    let record = folders::record::record_path(&admin);
    f.log.set_unix_now(1234);
    f.files.vanish_before_read(&record, 2);
    let answer = need_waiting(f.git, folder_log!(f), &*f.files, &a, &["needed".into()], "test", FOLDERS_WAIT);
    assert!(matches!(answer, Err(FolderError::RemovedMeanwhile { folder }) if folder == a));
    assert_eq!(need_records(f.git, &*f.files).unwrap(), wuji_types::NeedLog {
        records: vec![wuji_types::NeedRecord {
            time: 1234,
            zone: "red".into(),
            request: Some("one".into()),
            path: "needed".into(),
            gap: true,
            actor: "test".into(),
        }],
        unreadable: 0,
    });
    assert_eq!(f.files.read(&record).unwrap(), None);
    assert_eq!(f.git.sparse_list(&a).unwrap(), cone);
    assert_eq!(f.git.index_tree(&a).unwrap(), index);
    assert_eq!(files(), before);
    assert_eq!(super::maintenance_support::records(&f), log);
}

#[test]
fn set_zone_paths_and_move_wait_without_holding_store_lock() {
    let f = Fixture::new();
    let a = zone_folder(&f, "A");
    let admin = f.git.git_dir(&a).unwrap();
    let new = commit_paths(f.git, &f.head, &[("needed/file", Some(b"new\n"))], "new target");
    hold(&f, "A");
    let watch = Watch::new(&f);
    let paths = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &a, &["needed".into()], None, watch.wait()).unwrap_err();
    assert!(is_held(&paths), "{paths:?}");
    assert_eq!(read_folder_record(&*f.files, &admin).unwrap().unwrap().work_order_paths, ["needed"]);
    assert_eq!(f.git.sparse_list(&a).unwrap(), vec![PathBuf::from("kit/zone")]);
    let before = observe_folder(&f, &a, &admin);
    let moved = move_folder_with_receipts(f.git, folder_log!(f), &a, &f.head, &new, true, ACTOR, None, &|_: &Path| false, watch.wait()).unwrap_err();
    assert!(is_held(&moved), "{moved:?}");
    assert_eq!(observe_folder(&f, &a, &admin), before);
    assert_eq!(watch.notices(), vec![(LockName::Folder("A".into()), holder(), true); 2]);
}

#[test]
fn need_under_a_held_checkout_lock_is_recorded_then_refused() {
    let f = Fixture::new();
    let a = zone_folder(&f, "A");
    let admin = f.git.git_dir(&a).unwrap();
    hold(&f, "A");
    let watch = Watch::new(&f);
    let paths = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &a, &["kit/dependency".into()], None, watch.wait()).unwrap_err();
    let need = need_waiting(f.git, folder_log!(f), &*f.files, &a, &["needed".into()], "test", watch.wait()).err().unwrap();
    assert!(is_held(&paths), "{paths:?}");
    assert!(is_held(&need), "{need:?}");
    let record = read_folder_record(&*f.files, &admin).unwrap().unwrap();
    assert_eq!(record.work_order_paths, ["kit/dependency"]);
    assert_eq!(record.needed_paths, ["needed"]);
    let logged = need_records(f.git, &*f.files).unwrap();
    assert_eq!(logged.records.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["needed"]);
    assert_eq!(f.git.sparse_list(&a).unwrap(), vec![PathBuf::from("kit/zone")]);
    assert!(f.files.entry(&a.join("needed")).unwrap().is_none());
    assert_eq!(watch.notices(), vec![(LockName::Folder("A".into()), holder(), true); 2]);
}

fn occupy(a: &Attempts, k: u32) {
    a.f.files.write_whole(&a.folder(k).join("occupied"), b"occupied").unwrap();
}

fn attempts_stopped(a: &Attempts) -> AttemptsStopped {
    make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &["kit/zone".into()], 3, NO_WAIT).unwrap_err()
}

#[test]
fn attempt_store_refusal_carries_all_earlier_checkout_failures_in_order() {
    let a = Attempts::new();
    occupy(&a, 3);
    hold(&a.f, "try-1");
    hold(&a.f, "try-2");
    let stopped = attempts_stopped(&a);
    assert!(matches!(stopped.refusal, Some(FolderError::NotAFolder { path, .. }) if path == a.folder(3)));
    assert_eq!(stopped.checkouts.iter().map(|(k, _)| *k).collect::<Vec<_>>(), vec![1, 2]);
    assert!(stopped.checkouts.iter().all(|(_, error)| matches!(error, FolderError::Lock(_))));
    assert_eq!(stopped.made, 2);
}

#[test]
fn attempt_store_refusal_after_two_clean_makes_counts_two_made_with_no_checkouts() {
    let a = Attempts::new();
    occupy(&a, 3);
    let stopped = attempts_stopped(&a);
    assert!(matches!(stopped.refusal, Some(FolderError::NotAFolder { path, .. }) if path == a.folder(3)));
    assert_eq!(stopped.made, 2);
    assert!(stopped.checkouts.is_empty());
}

#[test]
fn attempt_checkout_refusal_after_every_store_step_counts_all_three_made() {
    let a = Attempts::new();
    hold(&a.f, "try-1");
    hold(&a.f, "try-2");
    let stopped = attempts_stopped(&a);
    assert!(stopped.refusal.is_none());
    assert_eq!(stopped.made, 3);
    assert!(matches!(stopped.checkouts.as_slice(), [(1, FolderError::Lock(_)), (2, FolderError::Lock(_))]));
}

fn release_error(holder: Option<LockRecord>) -> LockError {
    LockError::NotOurs { path: "folders.lock".into(), holder }
}

fn attempts_two_stopped(a: &Attempts) -> AttemptsStopped {
    make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &["kit/zone".into()], 2, NO_WAIT).unwrap_err()
}

#[test]
fn attempt_release_failure_after_work_checks_out_every_made_attempt() {
    let a = Attempts::new();
    a.f.log.fail_release_once(LockName::Folders, release_error(None));
    let stopped = attempts_two_stopped(&a);
    assert!(matches!(&stopped.refusal, Some(FolderError::Lock(LockError::NotOurs { path, holder: None })) if path == Path::new("folders.lock")), "{stopped:?}");
    assert_eq!(stopped.made, 2);
    assert!(stopped.checkouts.is_empty(), "{stopped:?}");
    for k in 1..=2 {
        assert!(a.f.files.entry(&a.folder(k).join("kit/zone/file")).unwrap().is_some(), "try-{k} not checked out");
    }
}

#[test]
fn attempt_release_failure_after_store_refusal_keeps_the_store_refusal() {
    let a = Attempts::new();
    occupy(&a, 2);
    a.f.log.fail_release_once(LockName::Folders, release_error(Some(holder())));
    let stopped = attempts_two_stopped(&a);
    assert!(matches!(&stopped.refusal, Some(FolderError::NotAFolder { path, .. }) if *path == a.folder(2)), "{stopped:?}");
    assert_eq!(stopped.made, 1);
    assert!(stopped.checkouts.is_empty(), "{stopped:?}");
    assert!(!store_lock_free(&a.f), "the folders release fault did not fire");
}

#[test]
fn a_locked_second_orphan_reports_the_first_remade_and_leaves_the_second_unchanged() {
    let a = Attempts::with(2);
    a.trysnap(1, true);
    a.trysnap(2, true);
    a.orphan(1);
    a.orphan(2);
    let before = a.f.git.index_tree(&a.folder(2)).unwrap();
    hold(&a.f, "try-2");
    match remake_orphans(a.f.git, folder_log!(a.f), &*a.f.files, "red", "one", ACTOR, NO_WAIT) {
        Err(RemakeStopped { remade, error: FolderError::Lock(_) }) => assert_eq!(remade, vec![a.folder(1)]),
        other => panic!("expected lock refusal after first remake, got {other:?}"),
    }
    assert!(a.f.git.read_ref(&try_ref(1)).unwrap().is_some());
    assert_eq!(a.f.git.read_ref(&try_ref(2)).unwrap(), None);
    assert_eq!(a.f.git.index_tree(&a.folder(2)).unwrap(), before);
}
