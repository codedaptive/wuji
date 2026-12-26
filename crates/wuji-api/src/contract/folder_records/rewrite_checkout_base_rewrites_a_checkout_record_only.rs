use super::{sample_checkout, sample_oid, sample_record};
use crate::contract::{FolderRecordsOwner, RecordSeed};
use crate::FolderRecords;
use std::path::Path;
use wuji_types::{CheckoutRecord, FolderError, FolderKind};

type Check = fn(&Path, &Result<CheckoutRecord, FolderError>) -> bool;
type Row = (&'static str, RecordSeed, Option<CheckoutRecord>, Option<CheckoutRecord>, Check);

pub fn rewrite_checkout_base_rewrites_a_checkout_record_only<O: FolderRecordsOwner>(make: impl Fn() -> O) {
    let rows: [Row; 3] = [
        (
            "checkout record",
            RecordSeed::Checkout(sample_checkout(sample_oid("1"))),
            Some(sample_checkout(sample_oid("1"))),
            Some(sample_checkout(sample_oid("2"))),
            |_, result| matches!(result, Ok(got) if *got == sample_checkout(sample_oid("2"))),
        ),
        (
            "request record",
            RecordSeed::Folder(sample_record(FolderKind::Request, Some("r1"), sample_oid("1"))),
            None,
            None,
            |folder, result| {
                matches!(
                    result,
                    Err(FolderError::DifferentFolder { path, existing })
                        if path == folder
                            && *existing == sample_record(FolderKind::Request, Some("r1"), sample_oid("1"))
                )
            },
        ),
        ("no record", RecordSeed::Missing, None, None, |folder, result| {
            matches!(result, Err(FolderError::NotAFolder { path, .. }) if path == folder)
        }),
    ];
    for (row, seed, before, after, check) in rows {
        let owner = make();
        let seeded = owner.seeded(&seed);
        let stored = seeded.records.read_checkout_record(&seeded.git_dir);
        assert!(matches!(&stored, Ok(v) if *v == before), "{row}, read before: {stored:?}");
        let result = seeded.records.rewrite_checkout_base(&seeded.folder, &sample_oid("2"));
        assert!(check(&seeded.folder, &result), "{row}: {result:?}");
        let stored = seeded.records.read_checkout_record(&seeded.git_dir);
        assert!(matches!(&stored, Ok(v) if *v == after), "{row}, read after: {stored:?}");
    }
}
