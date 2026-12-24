// codechi:test zit
use super::support::*;
use join::{BaseJoinAnswer, PartnerName};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs};

#[test]
fn partner_order_rebases_once_then_joins() {
    let (s, p2) = Scenario::two_partners();
    let log = LogMemory::new(&s.f.git);
    s.f.place_real(&s.zone, &s.request);
    let names = [
        PartnerName { zone: "p2".into(), request: None },
        PartnerName { zone: "p1".into(), request: None },
    ];
    let answer = s.f.join_with(&log, &s.base, &names).answer;
    let BaseJoinAnswer::Rebased { request_ref, from, to, base } = answer else {
        panic!("expected Rebased, got {answer:?}");
    };
    assert_eq!(request_ref, REAL_REQUEST_REF);
    assert_eq!(from, s.request);
    assert_eq!(base.partners, vec![partner("p2", &p2), partner("p1", &s.p1)]);
    let new_base = s.f.git.commit_info(&base.base).unwrap();
    assert_eq!(new_base.parents, vec![s.zone.clone(), p2, s.p1.clone()]);
    assert_eq!(new_base.tree, s.f.git.commit_info(&s.base.base).unwrap().tree);
    assert_eq!(s.f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
    let own_tree = s.f.tree(&[("shared", b"base\n"), ("zone", b"own\n"), ("partner", b"p1\n"), ("two", b"p2\n")]);
    let replayed = s.f.git.commit_info(&to).unwrap();
    assert_eq!(replayed.parents, vec![base.base.clone()]);
    assert_eq!(replayed.tree, own_tree);

    let answer = s.f.join_with(&log, &base, &names).answer;
    let BaseJoinAnswer::ZoneJoined { zone_ref, request_ref, from, request_from, to: joined } = answer else {
        panic!("expected ZoneJoined, got {answer:?}");
    };
    assert_eq!(zone_ref, ZONE_REF);
    assert_eq!(request_ref, REAL_REQUEST_REF);
    assert_eq!(from, s.zone);
    assert_eq!(request_from, to);
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(joined.clone()));
    assert_eq!(s.f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(joined.clone()));
    let info = s.f.git.commit_info(&joined).unwrap();
    assert_eq!(info.parents, vec![s.zone]);
    assert_eq!(info.tree, s.f.tree(&[("shared", b"base\n"), ("zone", b"own\n")]));
}

#[test]
fn partner_order_empty_names_join() {
    let (s, _) = Scenario::two_partners();
    let log = LogMemory::new(&s.f.git);
    s.f.place_real(&s.zone, &s.request);
    let answer = s.f.join_with(&log, &s.base, &[]).answer;
    let BaseJoinAnswer::ZoneJoined { zone_ref, request_ref, from, request_from, to } = answer else {
        panic!("expected ZoneJoined, got {answer:?}");
    };
    assert_eq!(zone_ref, ZONE_REF);
    assert_eq!(request_ref, REAL_REQUEST_REF);
    assert_eq!(from, s.zone);
    assert_eq!(request_from, s.request);
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(to.clone()));
    assert_eq!(s.f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
    let info = s.f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![s.zone]);
    assert_eq!(info.tree, s.f.tree(&[("shared", b"base\n"), ("zone", b"own\n")]));
}
