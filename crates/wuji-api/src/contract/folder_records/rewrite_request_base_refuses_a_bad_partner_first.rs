use super::{sample_oid, sample_record};
use crate::contract::{FolderRecordsOwner, RecordSeed};
use crate::FolderRecords;
use wuji_types::{FolderError, FolderKind, PlanError, RecordedBase, RequestPartner};

type Row = (&'static str, RecordSeed, RequestPartner, PlanError);

pub fn rewrite_request_base_refuses_a_bad_partner_first<O: FolderRecordsOwner>(make: impl Fn() -> O) {
    let rows: [Row; 2] = [
        (
            "bad zone",
            RecordSeed::Folder(sample_record(FolderKind::Request, Some("bad-zone"), sample_oid("1"))),
            RequestPartner { zone: ".z".into(), request: None, tip: sample_oid("3") },
            PlanError { reason: "zone name \".z\" starts with '.' or '-'".into() },
        ),
        (
            "bad request",
            RecordSeed::Folder(sample_record(FolderKind::Attempt(2), Some("bad-request"), sample_oid("1"))),
            RequestPartner { zone: "red".into(), request: Some("a..b".into()), tip: sample_oid("3") },
            PlanError { reason: "request name \"a..b\" holds \"..\"".into() },
        ),
    ];
    let unchanged = Some(RecordedBase { base: sample_oid("1"), partners: vec![] });
    for (row, seed, partner, refusal) in rows {
        let owner = make();
        let seeded = owner.seeded(&seed);
        let stored = seeded.records.read_recorded_base(&seeded.git_dir);
        assert!(matches!(&stored, Ok(v) if *v == unchanged), "{row}, read before: {stored:?}");
        let base = RecordedBase { base: sample_oid("2"), partners: vec![partner] };
        let result = seeded.records.rewrite_request_base(&seeded.folder, &base);
        assert!(matches!(&result, Err(FolderError::Plan(e)) if *e == refusal), "{row}: {result:?}");
        let stored = seeded.records.read_recorded_base(&seeded.git_dir);
        assert!(matches!(&stored, Ok(v) if *v == unchanged), "{row}, read after: {stored:?}");
    }
}
