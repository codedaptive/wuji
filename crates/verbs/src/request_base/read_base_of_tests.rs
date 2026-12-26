// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid, RecordError, RecordedBase, RequestPartner};

use super::{read_base_of, BaseReadError, FolderRecordsStandIn, StoredRecord};
use crate::context::FolderContext;

enum Expected {
    Exactly(Result<RecordedBase, BaseReadError>),
    FailedContaining(&'static str),
}

#[test]
fn read_base_of_answers_gone_only_when_the_folder_does_not_stand() {
    let checkout = CheckoutRecord {
        branch: "refs/heads/work".into(), parent: "refs/heads/main".into(),
        base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(), paths: vec![], actor: "work".into(),
    };
    let listed_checkout = CheckoutRecord {
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(), ..checkout.clone()
    };
    let folder = FolderRecord {
        kind: FolderKind::Request, zone: "zone".into(), request: Some("request".into()),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
        work_order_paths: vec![], needed_paths: vec![], parent: None,
    };
    let recorded_folder = FolderRecord {
        base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(), ..folder.clone()
    };
    let partner = RequestPartner {
        zone: "peer".into(), request: Some("other".into()),
        tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
    };
    let unreadable = || StoredRecord::Unreadable(RecordError { reason: "no key kind".into() });
    let rows = [
        ("checkout found", true, StoredRecord::Checkout(checkout), true, Expected::Exactly(Ok(RecordedBase {
            base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(), partners: vec![],
        }))),
        ("checkout error absent", true, unreadable(), false, Expected::Exactly(Err(BaseReadError::Gone))),
        ("checkout error present", true, unreadable(), true, Expected::FailedContaining("the folder record is not one Wuji writes: no key kind")),
        ("checkout missing absent", true, StoredRecord::Missing, false, Expected::Exactly(Err(BaseReadError::Gone))),
        ("checkout missing present", true, StoredRecord::Missing, true, Expected::Exactly(Err(BaseReadError::Failed("the checkout record of /f is missing".into())))),
        ("folder found", false, StoredRecord::Folder(recorded_folder, vec![partner]), true, Expected::Exactly(Ok(RecordedBase {
            base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
        }))),
    ];
    for (name, is_checkout, stored, stands, expected) in rows {
        let fs = Memory::new();
        if stands { fs.create_dir_all(Path::new("/f")).unwrap(); }
        let record = if is_checkout { ListedRecord::Checkout(listed_checkout.clone()) } else { ListedRecord::Folder(folder.clone()) };
        let context = FolderContext { toplevel: "/f".into(), git_dir: "/f/.git".into(), common: "/common".into(), record };
        let records = FolderRecordsStandIn { stored: RefCell::new(stored), rewrite_failure: None };
        let actual = read_base_of(&records, &fs, &context);
        match expected {
            Expected::Exactly(expected) => assert_eq!(actual, expected, "{name}"),
            Expected::FailedContaining(reason) => assert!(
                matches!(&actual, Err(BaseReadError::Failed(text)) if text.contains(reason)), "{name}: {actual:?}"
            ),
        }
    }
}
