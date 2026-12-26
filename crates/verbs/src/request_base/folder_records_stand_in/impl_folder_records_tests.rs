// codechi:test zut

use std::cell::RefCell;

use wuji_api::contract::{FolderRecordsOwner, RecordSeed, SeededRecords};
use wuji_types::RecordError;

use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

struct Owner;

impl FolderRecordsOwner for Owner {
    type Records<'a> = FolderRecordsStandIn;

    fn seeded(&self, seed: &RecordSeed) -> SeededRecords<FolderRecordsStandIn> {
        let stored = match seed {
            RecordSeed::Missing => StoredRecord::Missing,
            RecordSeed::Folder(record) => StoredRecord::Folder(record.clone(), vec![]),
            RecordSeed::Checkout(record) => StoredRecord::Checkout(record.clone()),
            RecordSeed::Undecodable => StoredRecord::Unreadable { error: RecordError { reason: "missing key \"request\"".into() }, names_checkout: false },
        };
        SeededRecords {
            records: FolderRecordsStandIn { stored: RefCell::new(stored), rewrite_failure: None, git_dir: "/f/.git".into() },
            folder: "/f".into(),
            git_dir: "/f/.git".into(),
        }
    }
}

fn fresh() -> Owner {
    Owner
}

wuji_api::contract_cases!(folder_records, fresh);
