// codechi:test zit
use super::maintenance_support::{observe_folder, ACTOR};
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::{
    drop_attempts_set_aside, drop_request_set_aside, keep_set_aside, make_checkout_folder_waiting,
    make_request_folder_waiting, need_waiting, restart_zone_waiting, rewrite_request_base, set_zone_merge,
    set_zone_paths_waiting,
};
use std::path::Path;
use wuji_api::GitRepo;
use wuji_types::{FolderError, RecordedBase, RestartZone};

const TOPIC: &str = "refs/heads/fix-a";
const TRY: &str = "refs/heads/try/red/one/1";
const ZONE: &str = "refs/heads/zone/red";

type Call = fn(&Fixture, &Path) -> Option<FolderError>;

#[test]
fn zone_request_and_attempt_functions_refuse_a_checkout_by_its_kind_and_change_nothing() {
    let rows: [(&str, &str, Call); 9] = [
        ("keep_set_aside", TRY, |f, _| {
            keep_set_aside(f.git, folder_log!(f), &*f.files, "red", "one", 1, &[], ACTOR, FOLDERS_WAIT).err()
        }),
        ("drop_attempts_set_aside", TRY, |f, _| {
            drop_attempts_set_aside(f.git, folder_log!(f), &*f.files, "red", "one", &[(1, true)], ACTOR, FOLDERS_WAIT)
                .err()
        }),
        ("drop_request_set_aside", TOPIC, |f, path| {
            drop_request_set_aside(
                f.git, folder_log!(f), &*f.files, path, true, &[], None, &|_: &Path| false, ACTOR, FOLDERS_WAIT,
            ).err()
        }),
        ("restart_zone_waiting", ZONE, |f, _| {
            let request = RestartZone {
                zone: "red", start: &f.head, origin_branch: "main", paths: &[], actor: ACTOR, key: None,
                protected: &[], receipts: &|_| false,
            };
            restart_zone_waiting(f.git, folder_log!(f), &*f.files, &request, FOLDERS_WAIT).err()
        }),
        ("set_zone_paths_waiting", TOPIC, |f, path| {
            set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, path, &["needed".into()], None, FOLDERS_WAIT).err()
        }),
        ("set_zone_merge", TOPIC, |f, path| set_zone_merge(f.git, &*f.files, path, None).err()),
        ("rewrite_request_base", TOPIC, |f, path| {
            let base = RecordedBase { base: f.head.clone(), partners: vec![] };
            rewrite_request_base(f.git, &*f.files, path, &base).err()
        }),
        ("need_waiting", TOPIC, |f, path| {
            need_waiting(f.git, folder_log!(f), &*f.files, path, &["needed".into()], ACTOR, FOLDERS_WAIT).err()
        }),
        ("make_request_folder_waiting", TOPIC, |f, path| {
            make_request_folder_waiting(
                &setup(f, path), folder_log!(f), "red", "two", &["kit/zone".into()], FOLDERS_WAIT,
            ).err()
        }),
    ];
    for (name, branch, call) in rows {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/req/red/one", None, &f.head);
        if branch != ZONE { set_ref(f.git, ZONE, None, &f.head); }
        let path = f.top.join("checkout");
        make_checkout_folder_waiting(
            &setup(&f, &path), folder_log!(f), "refs/heads/main", branch, &["kit/zone".into()], &f.head, FOLDERS_WAIT,
        ).unwrap();
        let git_dir = f.git.git_dir(&path).unwrap();
        let before = observe_folder(&f, &path, &git_dir);
        let error = call(&f, &path);
        assert!(matches!(&error, Some(FolderError::CheckoutFolder { path: named }) if *named == path), "{name}: {error:?}");
        assert_eq!(observe_folder(&f, &path, &git_dir), before, "{name}");
    }
}
