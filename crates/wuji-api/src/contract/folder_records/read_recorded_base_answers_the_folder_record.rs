use super::{sample_checkout, sample_oid, sample_record};
use crate::contract::{FolderRecordsOwner, RecordSeed};
use crate::FolderRecords;
use std::path::Path;
use wuji_types::{FolderError, FolderKind, RecordedBase};

type Check = fn(&Path, &Result<Option<RecordedBase>, FolderError>) -> bool;

pub fn read_recorded_base_answers_the_folder_record<O: FolderRecordsOwner>(make: impl Fn() -> O) {
    let rows: [(&str, RecordSeed, Check); 4] = [
        ("no record", RecordSeed::Missing, |_, result| matches!(result, Ok(None))),
        (
            "request record",
            RecordSeed::Folder(sample_record(FolderKind::Request, Some("r1"), sample_oid("1"))),
            |_, result| {
                matches!(result, Ok(Some(got)) if *got == RecordedBase { base: sample_oid("1"), partners: vec![] })
            },
        ),
        ("checkout record", RecordSeed::Checkout(sample_checkout(sample_oid("1"))), |_, result| {
            matches!(result, Ok(None))
        }),
        ("undecodable record", RecordSeed::Undecodable, |git_dir, result| {
            matches!(
                result,
                Err(FolderError::Record { path, error }) if path.starts_with(git_dir) && !error.reason.is_empty()
            )
        }),
    ];
    for (row, seed, check) in rows {
        let owner = make();
        let seeded = owner.seeded(&seed);
        let result = seeded.records.read_recorded_base(&seeded.git_dir);
        assert!(check(&seeded.git_dir, &result), "{row}: {result:?}");
    }
}
