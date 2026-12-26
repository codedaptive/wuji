// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use wuji_types::{FolderError, RecordError};

use super::read_recorded_base::read_recorded_base;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

#[test]
fn read_recorded_base_answers_an_unreadable_record_as_folders() {
    let error = RecordError { reason: "missing key \"request\"".into() };
    let rows = [("names a checkout", true, false), ("names no checkout", false, true)];
    for (name, names_checkout, expect_error) in rows {
        let records = FolderRecordsStandIn {
            stored: RefCell::new(StoredRecord::Unreadable { error: error.clone(), names_checkout }),
            rewrite_failure: None,
            git_dir: "/elsewhere/.git".into(),
        };
        let result = read_recorded_base(&records, Path::new("/f/.git"));
        if expect_error {
            assert!(matches!(&result, Err(FolderError::Record { path, error: actual })
                if path == &Path::new("/f/.git").join("wuji-folder.json") && actual == &error), "{name}: {result:?}");
        } else {
            assert!(matches!(&result, Ok(None)), "{name}: {result:?}");
        }
    }
}
