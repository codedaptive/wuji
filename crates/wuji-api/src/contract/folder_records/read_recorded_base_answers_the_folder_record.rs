use super::{sample_checkout, sample_oid, sample_record};
use crate::contract::{FolderRecordsOwner, RecordSeed};
use crate::FolderRecords;
use wuji_types::{FolderError, FolderKind, RecordedBase};

type Check = fn(&Result<Option<RecordedBase>, FolderError>) -> bool;

pub fn read_recorded_base_answers_the_folder_record<O: FolderRecordsOwner>(make: impl Fn() -> O) {
    let rows: [(&str, RecordSeed, Check); 4] = [
        ("no record", RecordSeed::Missing, |result| matches!(result, Ok(None))),
        (
            "request record",
            RecordSeed::Folder(sample_record(FolderKind::Request, Some("r1"), sample_oid("1"))),
            |result| {
                matches!(result, Ok(Some(got)) if *got == RecordedBase { base: sample_oid("1"), partners: vec![] })
            },
        ),
        ("checkout record", RecordSeed::Checkout(sample_checkout(sample_oid("1"))), |result| {
            matches!(result, Ok(None))
        }),
        ("undecodable record", RecordSeed::Undecodable, |result| matches!(result, Err(FolderError::Record { .. }))),
    ];
    for (row, seed, check) in rows {
        let owner = make();
        let seeded = owner.seeded(&seed);
        let result = seeded.records.read_recorded_base(&seeded.git_dir);
        assert!(check(&result), "{row}: {result:?}");
    }
}
