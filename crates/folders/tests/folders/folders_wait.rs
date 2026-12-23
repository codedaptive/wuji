// codechi:test zit
use std::{cell::RefCell, time::Duration};

use folders::{make_request_folder_waiting, FolderError, LockWait};
use wuji_api::{FileSystem, GitFolder};
use wuji_types::{LockError, LockName, LockRecord};

use super::maintenance_support::{records, refs};
use crate::support::{folder_log, set_ref, setup, Fixture};

#[test]
fn holder_kept_past_the_bound_refuses_without_creating_a_request() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let holder = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "other-command".into(), since: 123 };
    f.log.hold_lock(&LockName::Folders, holder.clone());
    let path = f.top.join("not-request");
    let before = refs(f.git);
    let notices = RefCell::new(Vec::new());
    let wait = LockWait {
        bound: Duration::from_millis(200),
        notify: &|name, held| notices.borrow_mut().push((name.clone(), held.clone())),
    };
    let error = make_request_folder_waiting(
        &setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], wait,
    ).unwrap_err();
    match error {
        FolderError::Lock(LockError::Held { holder: actual, .. }) => assert_eq!(actual, holder),
        other => panic!("expected held folders lock: {other:?}"),
    }
    assert_eq!(notices.into_inner(), vec![(LockName::Folders, holder)]);
    assert!(f.files.entry(&path).unwrap().is_none());
    assert_eq!(f.git.worktree_list().unwrap().len(), 1);
    assert_eq!(refs(f.git), before);
    assert!(records(&f).is_empty());
}
