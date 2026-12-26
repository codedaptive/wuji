// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{FolderKind, FolderRecord, ListedRecord, Oid, RecordError, RecordedBase, RequestPartner};

use super::{read_request_base, BaseReadError, FolderRecordsStandIn, StoredRecord};
use crate::context::FolderContext;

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
    let unreadable = || StoredRecord::Unreadable { error: RecordError { reason: "missing key \"request\"".into() }, names_checkout: false };
    let rows = [
        ("found", StoredRecord::Folder(recorded, vec![partner]), true, Ok(RecordedBase {
            base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
        })),
        ("missing absent", StoredRecord::Missing, false, Err(BaseReadError::Gone)),
        ("missing present", StoredRecord::Missing, true, Err(BaseReadError::Failed("the folder record of /f is missing".into()))),
        ("error absent", unreadable(), false, Err(BaseReadError::Gone)),
        ("error present", unreadable(), true, Err(BaseReadError::Failed(format!("{}: the folder record is not one Wuji writes: missing key \"request\"", Path::new("/f/.git").join("wuji-folder.json").display())))),
    ];
    for (name, stored, stands, expected) in rows {
        let fs = Memory::new();
        if stands { fs.create_dir_all(Path::new("/f")).unwrap(); }
        let records = FolderRecordsStandIn { stored: RefCell::new(stored), rewrite_failure: None, git_dir: "/elsewhere/.git".into() };
        let actual = read_request_base(&records, &fs, &folder);
        assert_eq!(actual, expected, "{name}");
    }
}
