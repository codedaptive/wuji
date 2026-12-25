// codechi:test zit
use super::support::*;
use wuji_types::{BaseJoinAnswer, PartnerName, OpBase, RequestBase};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs};

#[test]
fn partner_order_reordered_names_zone_join() {
    let (s, p2) = Scenario::two_partners();
    let log = LogMemory::new(&s.f.git);
    s.f.place_real(&s.zone, &s.request);
    let names = [
        PartnerName { zone: "p2".into(), request: None },
        PartnerName { zone: "p1".into(), request: None },
    ];
    let answer = s.f.join_with(&log, &s.base, &names).answer;
    let BaseJoinAnswer::ZoneJoined { zone_ref, request_ref, from, request_from, to: joined } = answer else {
        panic!("expected ZoneJoined, got {answer:?}");
    };
    assert_eq!(zone_ref, ZONE_REF);
    assert_eq!(request_ref, REAL_REQUEST_REF);
    assert_eq!(from, s.zone);
    assert_eq!(request_from, s.request);
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(joined.clone()));
    assert_eq!(s.f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(joined.clone()));
    let info = s.f.git.commit_info(&joined).unwrap();
    assert_eq!(info.parents, vec![s.zone.clone()]);
    assert_eq!(info.tree, s.f.tree(&[("shared", b"base\n"), ("zone", b"own\n")]));
    let before = RequestBase { base: s.base.base.clone(), partners: vec![partner("p1", &s.p1), partner("p2", &p2)] };
    assert_eq!(wuji_types::recorded_base(&done(&log, "join-zone-request")),
        OpBase::Recorded { before, after: RequestBase { base: s.zone.clone(), partners: vec![] } });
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
