// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use wuji_types::{request_branch, zone_branch, FolderError, FolderKind, FolderRecord, GitError, Oid, RecordError, RecordedBase, RequestPartner};

use super::rewrite_request_base::rewrite_request_base;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

#[test]
fn rewrite_request_base_refuses_a_bad_partner() {
    let original = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let rows = [
        ("bad zone", ".z", None, None, zone_branch(".z").unwrap_err()),
        ("bad request", "web", Some("a..b"), None, request_branch("web", "a..b").unwrap_err()),
        ("bad zone before a git failure", ".z", None, Some(GitError::no_folder(Path::new("/f"))), zone_branch(".z").unwrap_err()),
    ];
    for (name, zone, request, rewrite_failure, expected) in rows {
        let records = FolderRecordsStandIn {
            stored: RefCell::new(StoredRecord::Folder(
                FolderRecord {
                    kind: FolderKind::Request,
                    zone: "web".into(),
                    request: Some("fix-1".into()),
                    base: original.clone(),
                    work_order_paths: vec![],
                    needed_paths: vec![],
                    parent: None,
                },
                vec![],
            )),
            rewrite_failure,
            git_dir: "/f/.git".into(),
        };
        let base = RecordedBase {
            base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
            partners: vec![RequestPartner {
                zone: zone.into(),
                request: request.map(Into::into),
                tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            }],
        };

        let result = rewrite_request_base(&records, Path::new("/f"), &base);
        assert!(matches!(&result, Err(FolderError::Plan(e)) if *e == expected), "{name}: {result:?}");
        assert!(
            matches!(&*records.stored.borrow(), StoredRecord::Folder(record, partners)
                if record.base == original && partners.is_empty()),
            "{name}: stored record changed"
        );
    }
}

#[test]
fn rewrite_request_base_names_the_record_file_of_an_unreadable_record() {
    let error = RecordError { reason: "missing key \"request\"".into() };
    let records = FolderRecordsStandIn {
        stored: RefCell::new(StoredRecord::Unreadable { error: error.clone(), names_checkout: false }),
        rewrite_failure: None,
        git_dir: "/f/.git".into(),
    };
    let base = RecordedBase {
        base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
        partners: vec![],
    };
    let result = rewrite_request_base(&records, Path::new("/f"), &base);
    assert!(matches!(&result, Err(FolderError::Record { path, error: actual })
        if path == Path::new("/f/.git/wuji-folder.json") && actual == &error), "{result:?}");
    assert!(matches!(&*records.stored.borrow(), StoredRecord::Unreadable { error: actual, names_checkout: false } if actual == &error));
}
