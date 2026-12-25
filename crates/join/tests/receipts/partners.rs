// codechi:test zit
use super::{paths, support::*};
use join::{BaseJoinAnswer, PartnerMerge, ReleaseAnswer};
use wuji_types::Receipts;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::GitRefs;

macro_rules! partner_merge_cases {
    ($( $name:ident: ($zone:expr, $reverse:expr, $expected:expr) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let root = f.commit(&[(RECEIPT, b"base\n")], None, "root\n");
            let zone = f.commit(&[(RECEIPT, $zone)], Some(&root), "zone\n");
            let p1 = f.commit(&[(RECEIPT, b"p1\n")], Some(&root), "p1\n");
            let p2 = f.commit(&[(RECEIPT, b"p2\n")], Some(&root), "p2\n");
            let partners = if $reverse { vec![partner("p2", &p2), partner("p1", &p1)] }
                else { vec![partner("p1", &p1), partner("p2", &p2)] };
            let result = join::make_partner_merge_settling(&f.git, &zone, &partners, &Receipts(&receipt)).unwrap();
            assert_eq!(result.settled, paths(&[RECEIPT]));
            let PartnerMerge::Merged(base) = result.answer else { panic!("expected merged") };
            assert_eq!(f.contents(&base.base, RECEIPT), $expected);
        }
    )+};
}

partner_merge_cases! {
    make_partner_merge_zone_then_p1_p2: (b"zone\n", false, b"zone\n"),
    make_partner_merge_zone_then_p2_p1: (b"zone\n", true, b"zone\n"),
    make_partner_merge_restores_zone_after_clean_first_partner: (b"base\n", false, b"base\n"),
}

#[test]
fn join_on_base_with_origin_settling_remerges_moved_partner() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[(RECEIPT, b"base\n")], None, "root\n");
    let zone = f.commit(&[(RECEIPT, b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[(RECEIPT, b"base\n"), ("partner", b"one\n")], Some(&root), "p1\n");
    let PartnerMerge::Merged(base) = join::make_partner_merge_settling(&f.git, &zone, &[partner("p1", &p1)], &Receipts(&|_: &Path| false)).unwrap().answer else { panic!("expected base") };
    let request = f.commit(&[(RECEIPT, b"zone\n"), ("partner", b"one\n"), ("own", b"own\n")], Some(&base.base), "own\n");
    let moved = f.commit(&[(RECEIPT, b"partner moved\n"), ("partner", b"one\n")], Some(&p1), "moved\n");
    f.update(ZONE_REF, &zone);
    f.update("refs/heads/zone/p1", &moved);
    f.update(REAL_REQUEST_REF, &request);
    let result = join::join_on_base_with_origin_settling(&f.git, &log, &*f.files, top(), ZONE, REAL_REQUEST_REF, &base, None, &[], ACTOR, &Receipts(&receipt)).unwrap();
    assert_eq!(result.settled, paths(&[RECEIPT]));
    let BaseJoinAnswer::Rebased { to, .. } = result.answer.answer else { panic!("expected rebase") };
    assert_eq!(f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.contents(&to, RECEIPT), b"zone\n");
}

#[test]
fn release_partners_settling_takes_zone_receipt() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[(RECEIPT, b"base\n")], None, "root\n");
    let zone = f.commit(&[(RECEIPT, b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[(RECEIPT, b"partner\n")], Some(&root), "p1\n");
    let PartnerMerge::Merged(base) = join::make_partner_merge_settling(&f.git, &zone, &[partner("p1", &p1)], &Receipts(&|_: &Path| false)).unwrap().answer else { panic!("expected base") };
    let request = f.commit(&[(RECEIPT, b"request\n"), ("zone", b"zone\n"), ("own", b"own\n")], Some(&base.base), "own\n");
    f.update(REAL_REQUEST_REF, &request);
    let result = join::release_partners_settling(&f.git, &log, &*f.files, ZONE, REAL_REQUEST_REF, &base, ACTOR, &Receipts(&receipt)).unwrap();
    assert_eq!(result.settled, paths(&[RECEIPT]));
    let ReleaseAnswer::Released { to, .. } = result.answer else { panic!("expected release") };
    assert_eq!(f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.contents(&to, RECEIPT), b"base\n");
}
