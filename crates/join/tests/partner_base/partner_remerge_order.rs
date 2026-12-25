// codechi:test zit
use super::support::*;
use wuji_types::{BaseJoinAnswer, PartnerName};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs};

#[test]
fn partner_remerge_order_keeps_record_order() {
    let (s, p2) = Scenario::two_partners();
    let log = LogMemory::new(&s.f.git);
    s.f.place_real(&s.zone, &s.request);
    let p1new = s.f.commit(&[("shared", b"base\n"), ("partner", b"p1 advanced\n")], Some(&s.p1), "partner advance\n");
    s.f.update(P1_REF, &p1new);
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
    assert_eq!(base.partners, vec![partner("p1", &p1new), partner("p2", &p2)]);
    assert_eq!(s.f.git.commit_info(&base.base).unwrap().parents, vec![s.zone, p1new, p2]);
    assert_eq!(s.f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to));
}
