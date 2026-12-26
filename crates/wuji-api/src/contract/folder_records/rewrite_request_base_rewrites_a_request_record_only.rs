use super::{sample_checkout, sample_oid, sample_record};
use crate::contract::{FolderRecordsOwner, RecordSeed};
use crate::FolderRecords;
use std::path::Path;
use wuji_types::{FolderError, FolderKind, FolderRecord, Oid, RecordedBase};

type Check = fn(&Path, &Result<FolderRecord, FolderError>) -> bool;
type Row = (&'static str, RecordSeed, Option<RecordedBase>, Option<RecordedBase>, Check);

fn recorded(base: Oid) -> Option<RecordedBase> {
    Some(RecordedBase { base, partners: vec![] })
}

pub fn rewrite_request_base_rewrites_a_request_record_only<O: FolderRecordsOwner>(make: impl Fn() -> O) {
    let rows: [Row; 5] = [
        (
            "request record",
            RecordSeed::Folder(sample_record(FolderKind::Request, Some("r1"), sample_oid("1"))),
            recorded(sample_oid("1")),
            recorded(sample_oid("2")),
            |_, result| {
                matches!(
                    result,
                    Ok(got) if *got == sample_record(FolderKind::Request, Some("r1"), sample_oid("2"))
                )
            },
        ),
        (
            "zone record",
            RecordSeed::Folder(sample_record(FolderKind::Zone, None, sample_oid("1"))),
            recorded(sample_oid("1")),
            recorded(sample_oid("1")),
            |folder, result| {
                matches!(result, Err(FolderError::ZoneFolder { path, zone }) if path == folder && zone == "red")
            },
        ),
        (
            "attempt record",
            RecordSeed::Folder(sample_record(FolderKind::Attempt(2), Some("r1"), sample_oid("1"))),
            recorded(sample_oid("1")),
            recorded(sample_oid("1")),
            |folder, result| matches!(result, Err(FolderError::AttemptFolder { path, k: 2 }) if path == folder),
        ),
        ("checkout record", RecordSeed::Checkout(sample_checkout(sample_oid("1"))), None, None, |folder, result| {
            matches!(result, Err(FolderError::CheckoutFolder { path }) if path == folder)
        }),
        ("no record", RecordSeed::Missing, None, None, |folder, result| {
            matches!(result, Err(FolderError::NotAFolder { path, .. }) if path == folder)
        }),
    ];
    let base = RecordedBase { base: sample_oid("2"), partners: vec![] };
    for (row, seed, before, after, check) in rows {
        let owner = make();
        let seeded = owner.seeded(&seed);
        let stored = seeded.records.read_recorded_base(&seeded.git_dir);
        assert!(matches!(&stored, Ok(v) if *v == before), "{row}, read before: {stored:?}");
        let result = seeded.records.rewrite_request_base(&seeded.folder, &base);
        assert!(check(&seeded.folder, &result), "{row}: {result:?}");
        let stored = seeded.records.read_recorded_base(&seeded.git_dir);
        assert!(matches!(&stored, Ok(v) if *v == after), "{row}, read after: {stored:?}");
    }
}
