// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid, RecordError, RecordedBase, RequestPartner};

use super::{read_base_of, BaseReadError, FolderRecordsStandIn, StoredRecord};
use crate::context::FolderContext;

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
    let unreadable = || StoredRecord::Unreadable { error: RecordError { reason: "missing key \"base\"".into() }, names_checkout: true };
    let rows = [
        ("checkout found", true, StoredRecord::Checkout(checkout), true, Ok(RecordedBase {
            base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(), partners: vec![],
        })),
        ("checkout error absent", true, unreadable(), false, Err(BaseReadError::Gone)),
        ("checkout error present", true, unreadable(), true, Err(BaseReadError::Failed(format!("{}: the folder record is not one Wuji writes: missing key \"base\"", Path::new("/f/.git").join("wuji-folder.json").display())))),
        ("checkout missing absent", true, StoredRecord::Missing, false, Err(BaseReadError::Gone)),
        ("checkout missing present", true, StoredRecord::Missing, true, Err(BaseReadError::Failed("the checkout record of /f is missing".into()))),
        ("folder found", false, StoredRecord::Folder(recorded_folder, vec![partner]), true, Ok(RecordedBase {
            base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
        })),
    ];
    for (name, is_checkout, stored, stands, expected) in rows {
        let fs = Memory::new();
        if stands { fs.create_dir_all(Path::new("/f")).unwrap(); }
        let record = if is_checkout { ListedRecord::Checkout(listed_checkout.clone()) } else { ListedRecord::Folder(folder.clone()) };
        let context = FolderContext { toplevel: "/f".into(), git_dir: "/f/.git".into(), common: "/common".into(), record };
        let records = FolderRecordsStandIn { stored: RefCell::new(stored), rewrite_failure: None, git_dir: "/elsewhere/.git".into() };
        let actual = read_base_of(&records, &fs, &context);
        assert_eq!(actual, expected, "{name}");
    }
}
