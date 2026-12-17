// codechi:test rit
use super::support::*;
use join::{BaseJoinAnswer, RecordedBase, RequestBase};
use oplog::OpPhase;

#[test]
fn empty_names_join_unchanged_recorded_partners() {
    let s = Scenario::new(false);
    s.f.checkout_real(&s.zone, &s.request);
    let answer = s.f.join_with(&s.base, &[]).answer;
    assert!(matches!(answer, BaseJoinAnswer::ZoneJoined { .. }), "{answer:?}");
    let BaseJoinAnswer::ZoneJoined { zone_ref, request_ref, from, request_from, to } = answer else { unreachable!() };
    assert_eq!(zone_ref, ZONE_REF);
    assert_eq!(request_ref, REAL_REQUEST_REF);
    assert_eq!(from, s.zone);
    assert_eq!(request_from, s.request);
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(to.clone()));
    assert_eq!(s.f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(s.f.git.commit_info(&to).unwrap().parents, vec![s.zone.clone()]);
    let op = oplog::read_valued_log(&s.f.repo.path.join(".git")).unwrap().records.into_iter()
        .rev().find(|op| op.record.kind == "join-zone-request" && op.record.phase == OpPhase::Done).unwrap();
    assert_eq!(join::recorded_base(&op), RecordedBase::Recorded {
        before: s.base, after: RequestBase { base: s.zone, partners: vec![] },
    });
}

#[test]
fn empty_names_rebase_with_moved_recorded_partner() {
    let s = Scenario::new(false);
    let moved = s.f.commit(&[("shared", b"base\n"), ("partner", b"p1 advanced\n")], Some(&s.p1), "partner advance\n");
    s.f.update(P1_REF, &moved);
    s.f.checkout_real(&s.zone, &s.request);
    let answer = s.f.join_with(&s.base, &[]).answer;
    assert!(matches!(answer, BaseJoinAnswer::Rebased { .. }), "{answer:?}");
    let BaseJoinAnswer::Rebased { base, .. } = answer else { unreachable!() };
    assert_eq!(base.partners, vec![partner("p1", &moved)]);
    assert_eq!(s.f.git.commit_info(&base.base).unwrap().parents, vec![s.zone, moved]);
}
