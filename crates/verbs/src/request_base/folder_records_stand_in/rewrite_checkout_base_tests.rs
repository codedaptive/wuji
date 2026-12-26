// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use wuji_types::{FolderError, Oid, RecordError};

use super::rewrite_checkout_base::rewrite_checkout_base;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

#[test]
fn rewrite_checkout_base_names_the_record_file_of_an_unreadable_record() {
    let error = RecordError { reason: "missing key \"base\"".into() };
    let records = FolderRecordsStandIn {
        stored: RefCell::new(StoredRecord::Unreadable { error: error.clone(), names_checkout: true }),
        rewrite_failure: None,
        git_dir: "/f/.git".into(),
    };
    let base = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let result = rewrite_checkout_base(&records, Path::new("/f"), &base);
    assert!(matches!(&result, Err(FolderError::Record { path, error: actual })
        if path == Path::new("/f/.git/wuji-folder.json") && actual == &error), "{result:?}");
    assert!(matches!(&*records.stored.borrow(), StoredRecord::Unreadable { error: actual, names_checkout: true } if actual == &error));
}
