use super::{sample_checkout, sample_oid, sample_record};
use crate::contract::{FolderRecordsOwner, RecordSeed};
use crate::FolderRecords;
use wuji_types::FolderKind;

pub fn read_checkout_record_answers_the_checkout_record<O: FolderRecordsOwner>(make: impl Fn() -> O) {
    let rows = [
        ("no record", RecordSeed::Missing, None),
        (
            "checkout record",
            RecordSeed::Checkout(sample_checkout(sample_oid("1"))),
            Some(sample_checkout(sample_oid("1"))),
        ),
        ("request record", RecordSeed::Folder(sample_record(FolderKind::Request, Some("r1"), sample_oid("1"))), None),
    ];
    for (row, seed, expected) in rows {
        let owner = make();
        let seeded = owner.seeded(&seed);
        let result = seeded.records.read_checkout_record(&seeded.git_dir);
        assert!(matches!(&result, Ok(got) if *got == expected), "{row}: {result:?}");
    }
}
