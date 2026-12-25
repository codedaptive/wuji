// codechi:test zit
use super::support::*;
use wuji_types::{AsZone, BaseJoinAnswer, Joining, Partner, PartnerName, RequestBase};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs};

#[derive(Clone, Copy)]
enum SideCase { Branch, Gone, Joined, Own, Cut, Unreadable, UnreadableCut, Zone }

fn side_case(case: SideCase) {
    let f = Fixture::new();
    let root = f.commit(&[("root", b"root\n")], None, "root\n");
    let message = match case {
        SideCase::Own | SideCase::Cut => OWN_MESSAGE,
        SideCase::Unreadable | SideCase::UnreadableCut => "partner\n\nWuji-Change-Id: zzz\n",
        _ => "partner\n",
    };
    let branch = f.commit(&[("root", b"root\n"), ("side", b"side\n")], Some(&root), message);
    let zone = if matches!(case, SideCase::Joined) {
        f.commit(&[("root", b"root\n"), ("side", b"side\n"), ("zone", b"zone\n")], Some(&branch), "zone\n")
    } else { root.clone() };
    f.update(P1_REF, &zone);
    if !matches!(case, SideCase::Gone) {
        f.update(&request_partner_ref("p1", "feature"), &branch);
    }
    let name = PartnerName { zone: "p1".into(), request: if matches!(case, SideCase::Zone) { None } else { Some("feature".into()) } };
    let joining = Joining { zone: ZONE.into(), request: "zit".into(), zone_tip: root };
    let result = join::partner_side(&f.git, &name, if matches!(case, SideCase::Cut | SideCase::UnreadableCut) { None } else { Some(&joining) }).unwrap();
    let (tip, why) = match case {
        SideCase::Branch | SideCase::Cut | SideCase::UnreadableCut => (branch, None),
        SideCase::Gone | SideCase::Joined => (zone, Some("joined or gone")),
        SideCase::Own => (zone, Some("holds this request's own work")),
        SideCase::Unreadable => (zone, Some("holds a commit whose trailers cannot be read")),
        SideCase::Zone => (zone, None),
    };
    assert_eq!(result.tip, tip);
    assert_eq!(result.as_zone.as_deref(), why);
}

macro_rules! side_rows {
    ($($name:ident: $case:ident),+ $(,)?) => { $(#[test] fn $name() { side_case(SideCase::$case); })+ };
}
side_rows! {
    request_branch_tip: Branch,
    request_branch_gone: Gone,
    request_branch_joined: Joined,
    request_branch_holds_own_work: Own,
    cut_does_not_apply_own_work_rule: Cut,
    request_branch_unreadable: Unreadable,
    cut_does_not_apply_unreadable_rule: UnreadableCut,
    zone_partner_tip: Zone,
}

#[test]
fn join_with_own_work_in_partner_keeps_every_commit() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("root", b"root\n")], None, "root\n");
    let zone = f.commit(&[("root", b"root\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let own1 = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("own1", b"first\n")], Some(&zone), OWN_MESSAGE);
    let own2 = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("own1", b"first\n"), ("own2", b"second\n")], Some(&own1), OWN_MESSAGE);
    let partner_zone = f.commit(&[("root", b"root\n"), ("partner-zone", b"p\n")], Some(&root), "partner zone\n");
    let branch = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("own1", b"first\n"), ("own2", b"second\n"), ("partner", b"p\n")], Some(&own2), "partner\n");
    f.update(P1_REF, &partner_zone);
    f.update(&request_partner_ref("p1", "feature"), &branch);
    f.place_real(&zone, &own2);
    let names = [PartnerName { zone: "p1".into(), request: Some("feature".into()) }];
    let before = RequestBase { base: zone.clone(), partners: vec![] };
    let result = f.join_with(&log, &before, &names);
    assert_eq!(result.as_zone, vec![AsZone { zone: "p1".into(), request: "feature".into(), why: "holds this request's own work".into() }]);
    let BaseJoinAnswer::Rebased { base, .. } = result.answer else { panic!("expected rebase") };
    assert_eq!(base.partners, vec![Partner { zone: "p1".into(), request: Some("feature".into()), tip: partner_zone }]);
    let result = f.join_with(&log, &base, &names);
    assert!(matches!(result.answer, BaseJoinAnswer::ZoneJoined { .. }));
    let tip = f.git.read_ref(ZONE_REF).unwrap().unwrap();
    assert_eq!(f.git.commit_info(&tip).unwrap().tree,
        f.tree(&[("root", b"root\n"), ("zone", b"zone\n"), ("own1", b"first\n"), ("own2", b"second\n")]));
}

#[test]
fn join_with_adds_partner_to_plain_record() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("root", b"root\n")], None, "root\n");
    let zone = f.commit(&[("root", b"root\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("root", b"root\n"), ("partner", b"p\n")], Some(&root), "partner\n");
    let own = f.commit(&[("root", b"root\n"), ("zone", b"zone\n"), ("own", b"own\n")], Some(&zone), OWN_MESSAGE);
    f.update(P1_REF, &p1); f.place_real(&zone, &own);
    let result = f.join_with(&log, &RequestBase { base: zone, partners: vec![] }, &[PartnerName { zone: "p1".into(), request: None }]);
    assert!(result.as_zone.is_empty());
    let BaseJoinAnswer::Rebased { base, .. } = result.answer else { panic!("expected rebase") };
    assert_eq!(base.partners, vec![Partner { zone: "p1".into(), request: None, tip: p1 }]);
}
