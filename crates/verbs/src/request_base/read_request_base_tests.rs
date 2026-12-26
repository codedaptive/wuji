// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{FolderKind, FolderRecord, ListedRecord, Oid, RecordError, RecordedBase, RequestPartner};

use super::{read_request_base, BaseReadError, FolderRecordsStandIn, StoredRecord};
use crate::context::FolderContext;

enum Expected {
    Exactly(Result<RecordedBase, BaseReadError>),
    FailedContaining(&'static str),
}

#[test]
fn read_request_base_distinguishes_missing_folder_from_record_failure() {
    let record = FolderRecord {
        kind: FolderKind::Request, zone: "zone".into(), request: Some("request".into()),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
        work_order_paths: vec![], needed_paths: vec![], parent: None,
    };
    let folder = FolderContext {
        toplevel: "/f".into(), git_dir: "/f/.git".into(), common: "/common".into(),
        record: ListedRecord::Folder(record.clone()),
    };
    let recorded = FolderRecord {
        base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(), ..record
    };
    let partner = RequestPartner {
        zone: "peer".into(), request: Some("other".into()),
        tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
    };
    let unreadable = || StoredRecord::Unreadable(RecordError { reason: "no key kind".into() });
    let rows = [
        ("found", StoredRecord::Folder(recorded, vec![partner]), true, Expected::Exactly(Ok(RecordedBase {
            base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
        }))),
        ("missing absent", StoredRecord::Missing, false, Expected::Exactly(Err(BaseReadError::Gone))),
        ("missing present", StoredRecord::Missing, true, Expected::Exactly(Err(BaseReadError::Failed("the folder record of /f is missing".into())))),
        ("error absent", unreadable(), false, Expected::Exactly(Err(BaseReadError::Gone))),
        ("error present", unreadable(), true, Expected::FailedContaining("the folder record is not one Wuji writes: no key kind")),
    ];
    for (name, stored, stands, expected) in rows {
        let fs = Memory::new();
        if stands { fs.create_dir_all(Path::new("/f")).unwrap(); }
        let records = FolderRecordsStandIn { stored: RefCell::new(stored), rewrite_failure: None };
        let actual = read_request_base(&records, &fs, &folder);
        match expected {
            Expected::Exactly(expected) => assert_eq!(actual, expected, "{name}"),
            Expected::FailedContaining(reason) => assert!(
                matches!(&actual, Err(BaseReadError::Failed(text)) if text.contains(reason)), "{name}: {actual:?}"
            ),
        }
    }
}
