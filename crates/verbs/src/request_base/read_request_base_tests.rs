// codechi:test zut

use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid, RecordedBase, RequestPartner};

use super::records_answer::Answer;
use super::records_stand_in::Records;
use super::{read_request_base, BaseReadError};
use crate::context::FolderContext;

#[test]
fn read_request_base_distinguishes_missing_folder_from_record_failure() {
    let folder = FolderContext {
        toplevel: "/f".into(), git_dir: "/f/.git".into(), common: "/common".into(),
        record: ListedRecord::Folder(FolderRecord {
            kind: FolderKind::Request, zone: "zone".into(), request: Some("request".into()),
            base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
            work_order_paths: vec![], needed_paths: vec![], parent: None,
        }),
    };
    let checkout = CheckoutRecord {
        branch: "refs/heads/work".into(), parent: "refs/heads/main".into(),
        base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(), paths: vec![], actor: "work".into(),
    };
    let base = RecordedBase {
        base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
        partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
    };
    let rows = [
        ("found", Answer::Found, true, Ok(RecordedBase {
            base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
        })),
        ("missing absent", Answer::Missing, false, Err(BaseReadError::Gone)),
        ("missing present", Answer::Missing, true, Err(BaseReadError::Failed("the folder record of /f is missing".into()))),
        ("error absent", Answer::Error, false, Err(BaseReadError::Gone)),
        ("error present", Answer::Error, true, Err(BaseReadError::Failed("attempts of the request at /f remain: try1; nothing changed".into()))),
    ];
    for (name, answer, stands, expected) in rows {
        let fs = Memory::new();
        if stands { fs.create_dir_all(Path::new("/f")).unwrap(); }
        let records = Records { answer, checkout: checkout.clone(), base: base.clone() };
        assert_eq!(read_request_base(&records, &fs, &folder), expected, "{name}");
    }
}
