// codechi:test zit
use super::support::*;
use wuji_types::{AsZone, BaseJoinAnswer, JoinAnswer, LeftPartner, Partner, PartnerName, RequestBase, ResolvedBase};
use oplog_memory::LogMemory;
use std::path::PathBuf;
use wuji_api::{GitObjects, GitRefs};

#[test]
fn set_partner_holding_own_work_and_in_the_zone_is_dropped_from_the_base() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("root", b"root\n")], None, "root\n");
    let zone = f.commit(&[("root", b"root\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    f.update(P1_REF, &root);
    let b0 = f.commit(&[("root", b"root\n"), ("partner", b"p0\n")], Some(&root), "partner\n");
    f.update(&request_partner_ref("p1", "feature"), &b0);
    let partner = Partner { zone: "p1".into(), request: Some("feature".into()), tip: b0.clone() };
    let base = f.merge(&zone, &[partner.clone()]);
    assert_eq!(base.partners, vec![partner]);
    assert_eq!(f.git.commit_info(&base.base).unwrap().parents, vec![zone.clone(), b0]);
    let own = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("partner", b"p0\n"), ("own", b"own\n")],
        Some(&base.base), OWN_MESSAGE);
    f.place_real(&zone, &own);
    let b1 = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("partner", b"p1 fix\n"), ("own", b"own\n")],
        Some(&own), "partner fix\n");
    f.update(&request_partner_ref("p1", "feature"), &b1);
    let names = [PartnerName { zone: "p1".into(), request: Some("feature".into()) }];
    let r = f.join_with(&log, &base, &names);
    assert_eq!(r.as_zone, vec![AsZone { zone: "p1".into(), request: "feature".into(), why: "holds this request's own work".into() }]);
    let BaseJoinAnswer::Rebased { base: new, to, .. } = r.answer else { panic!("expected Rebased, got {:?}", r.answer) };
    assert_eq!(new, RequestBase { base: zone.clone(), partners: vec![] });
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![zone.clone()]);
    assert_eq!(info.tree, f.tree(&[("root", b"root\n"), ("zone", b"zone\n"), ("own", b"own\n")]));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone));
    let r2 = f.join_with(&log, &new, &names);
    assert!(matches!(r2.answer, BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { .. })), "{:?}", r2.answer);
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(to));
}

#[test]
fn set_request_left_by_its_resolve_remerges_and_its_next_resolve_keeps_the_partners() {
    fn round(f: &Fixture, log: &Log<'_>, base: &RequestBase, names: &[PartnerName]) -> (JoinAnswer, Option<ResolvedBase>) {
        let result = f.join_with(log, base, names);
        let BaseJoinAnswer::Plain(answer) = result.answer else { panic!("expected Plain, got {:?}", result.answer) };
        assert!(matches!(&answer, JoinAnswer::Conflicted { files, .. }
            if *files == vec![PathBuf::from("shared.lock")]), "{answer:?}");
        let tree = f.tree(&[("shared.lock", b"resolved app\n"), ("zone", b"zone\n")]);
        let first = f.resolve(log, &tree);
        assert!(matches!(first, (JoinAnswer::FilesWritten { .. }, None)), "{first:?}");
        f.write_folder_file("shared.lock", b"resolved app\n");
        let (resolved, answered_base) = f.resolve(log, &tree);
        assert!(matches!(resolved, JoinAnswer::Rebased { .. }), "{resolved:?}");
        (answer, answered_base)
    }

    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared.lock", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared.lock", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared.lock", b"partner\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let base = f.merge(&zone, &[partner("p1", &p1)]);
    assert_eq!(f.git.commit_info(&base.base).unwrap().tree,
        f.tree(&[("shared.lock", b"partner\n"), ("zone", b"zone\n")]));
    let request = f.commit(&[("shared.lock", b"partner\nrequest\n"), ("zone", b"zone\n")],
        Some(&base.base), OWN_MESSAGE);
    f.place_real(&zone, &request);
    let names = [PartnerName { zone: "p1".into(), request: None }];
    let (_, b1) = round(&f, &log, &base, &names);
    assert_eq!(b1, Some(ResolvedBase {
        base: RequestBase { base: zone.clone(), partners: vec![] },
        left_partners: vec![LeftPartner { zone: "p1".into(), files: vec![PathBuf::from("shared.lock")] }],
    }));
    let (_, b2) = round(&f, &log, &b1.unwrap().base, &names);
    assert_eq!(b2, Some(ResolvedBase {
        base: RequestBase { base: base.base.clone(), partners: vec![partner("p1", &p1)] },
        left_partners: vec![],
    }));
    assert_eq!(f.git.commit_info(&base.base).unwrap().parents, vec![zone.clone(), p1]);
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone));
}

#[test]
fn set_request_partner_unmoved_join_takes_only_own_diff_onto_the_zone() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("root", b"root\n")], None, "root\n");
    let zone = f.commit(&[("root", b"root\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    f.update(P1_REF, &root);
    let partner_tip = f.commit(&[("root", b"root\n"), ("lib/span.py", b"span\n")], Some(&root), "partner\n");
    let partner_ref = request_partner_ref("p1", "feature");
    f.update(&partner_ref, &partner_tip);
    let base = f.merge(&zone, &[Partner { zone: "p1".into(), request: Some("feature".into()), tip: partner_tip.clone() }]);
    let merge_info = f.git.commit_info(&base.base).unwrap();
    assert_eq!(merge_info.parents, vec![zone.clone(), partner_tip.clone()]);
    assert_eq!(merge_info.tree, f.tree(&[("root", b"root\n"), ("zone", b"zone\n"), ("lib/span.py", b"span\n")]));
    let own = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("lib/span.py", b"span\n"),
        ("lib/cost.py", b"from .span import x\n")], Some(&base.base), OWN_MESSAGE);
    f.place_real(&zone, &own);
    let names = [PartnerName { zone: "p1".into(), request: Some("feature".into()) }];
    let r = f.join_with(&log, &base, &names);
    assert!(r.as_zone.is_empty());
    let BaseJoinAnswer::ZoneJoined { from, to, .. } = r.answer else { panic!("expected ZoneJoined, got {:?}", r.answer) };
    assert_eq!(from, zone);
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![zone]);
    assert_eq!(info.tree, f.tree(&[("root", b"root\n"), ("zone", b"zone\n"), ("lib/cost.py", b"from .span import x\n")]));
    assert_eq!(f.git.read_ref(&partner_ref).unwrap(), Some(partner_tip));
}
