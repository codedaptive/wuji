// codechi:test zut

use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid, RecordedBase, RequestPartner};

use super::records_answer::Answer;
use super::records_stand_in::Records;
use super::{read_base_of, BaseReadError};
use crate::context::FolderContext;

#[test]
fn read_base_of_answers_gone_only_when_the_folder_does_not_stand() {
    let checkout_base = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let recorded_base = Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap();
    let listed_base = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let checkout = CheckoutRecord {
        branch: "refs/heads/work".into(), parent: "refs/heads/main".into(), base: checkout_base.clone(),
        paths: vec![], actor: "work".into(),
    };
    let listed_checkout = CheckoutRecord { base: listed_base.clone(), ..checkout.clone() };
    let folder = FolderRecord {
        kind: FolderKind::Request, zone: "zone".into(), request: Some("request".into()), base: listed_base.clone(),
        work_order_paths: vec![], needed_paths: vec![], parent: None,
    };
    let base = RecordedBase {
        base: recorded_base.clone(),
        partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: listed_base }],
    };
    let rows = [
        ("checkout found", true, Answer::Found, true, Ok(RecordedBase { base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(), partners: vec![] })),
        ("checkout error absent", true, Answer::Error, false, Err(BaseReadError::Gone)),
        ("checkout error present", true, Answer::Error, true, Err(BaseReadError::Failed("attempts of the request at /f remain: try1; nothing changed".into()))),
        ("checkout missing absent", true, Answer::Missing, false, Err(BaseReadError::Gone)),
        ("checkout missing present", true, Answer::Missing, true, Err(BaseReadError::Failed("the checkout record of /f is missing".into()))),
        ("folder found", false, Answer::Found, true, Ok(RecordedBase {
            base: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
            partners: vec![RequestPartner { zone: "peer".into(), request: Some("other".into()), tip: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap() }],
        })),
    ];
    for (name, is_checkout, answer, stands, expected) in rows {
        let fs = Memory::new();
        if stands { fs.create_dir_all(Path::new("/f")).unwrap(); }
        let record = if is_checkout { ListedRecord::Checkout(listed_checkout.clone()) } else { ListedRecord::Folder(folder.clone()) };
        let context = FolderContext { toplevel: "/f".into(), git_dir: "/f/.git".into(), common: "/common".into(), record };
        let records = Records { answer, checkout: checkout.clone(), base: base.clone() };
        assert_eq!(read_base_of(&records, &fs, &context), expected, "{name}");
    }
}
