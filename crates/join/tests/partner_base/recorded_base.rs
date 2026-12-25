// codechi:test zit
use super::support::*;
use join::{BaseJoinAnswer, JoinAnswer, RecordedBase, RequestBase, ResolvedBase};
use oplog_memory::LogMemory;
use wuji_api::GitRefs;
use wuji_types::Oid;

fn check_recorded(f: &Fixture, log: &Log<'_>, kind: &str, before: RequestBase, after: RequestBase) {
    let op = done(log, kind);
    assert_eq!(join::recorded_base(&op), RecordedBase::Recorded { before, after });
    assert!(!op.record.moves.is_empty());
    for movement in &op.record.moves {
        assert_eq!(f.git.read_ref(&movement.refname).unwrap(), Some(movement.new.clone()));
        assert_ne!(movement.old, Some(movement.new.clone()));
    }
}

fn plain_scenario(conflict: bool) -> (Fixture, RequestBase, Oid) {
    let f = Fixture::new();
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone_shared: &[u8] = if conflict { b"zone\n" } else { b"base\n" };
    let zone = f.commit(&[("shared", zone_shared), ("zone", b"zone\n")], Some(&root), "zone\n");
    let request_shared: &[u8] = if conflict { b"request\n" } else { b"base\n" };
    let request = f.commit(&[("shared", request_shared), ("own", b"own\n")], Some(&root), "request\n");
    f.place(&zone, &request);
    (f, RequestBase { base: root, partners: vec![] }, zone)
}

#[test]
fn partner_rebase_records_bases() {
    let s = Scenario::new(false);
    let log = LogMemory::new(&s.f.git);
    let current = s.f.commit(&[("shared", b"base\n"), ("partner", b"advanced\n")], Some(&s.p1), "advance\n");
    s.f.update(P1_REF, &current);
    let tree = s.f.tree(&[("shared", b"base\n"), ("zone", b"zone\n"), ("partner", b"advanced\n")]);
    let expected = s.f.merged_base(&tree, &s.zone, &[partner("p1", &current)]);
    let BaseJoinAnswer::Rebased { base, .. } = s.f.join(&log, &s.base) else { panic!("expected partner rebase") };
    assert_eq!(base, expected);
    check_recorded(&s.f, &log, "join-rebase", s.base, expected);
}

#[test]
fn plain_rebase_records_bases() {
    let (f, before, zone) = plain_scenario(false);
    let log = LogMemory::new(&f.git);
    assert!(matches!(f.join(&log, &before), BaseJoinAnswer::Plain(JoinAnswer::Rebased { .. })));
    check_recorded(&f, &log, "join-rebase", before, RequestBase { base: zone, partners: vec![] });
}

#[test]
fn zone_join_records_bases() {
    let s = Scenario::new(false);
    let log = LogMemory::new(&s.f.git);
    assert!(matches!(s.f.join(&log, &s.base), BaseJoinAnswer::ZoneJoined { .. }));
    check_recorded(&s.f, &log, "join-zone-request", s.base, RequestBase { base: s.zone, partners: vec![] });
}

fn finish_conflict(f: &Fixture, log: &Log<'_>, tree: &Oid, after: &RequestBase) {
    assert!(matches!(f.resolve(log, tree), (JoinAnswer::FilesWritten { .. }, None)));
    f.write_folder_file("shared", b"resolved\n");
    let (answer, base) = f.resolve(log, tree);
    assert!(matches!(answer, JoinAnswer::Rebased { .. }));
    assert_eq!(base, Some(ResolvedBase { base: after.clone(), left_partners: vec![] }));
    let op = done(log, "join-rebase");
    assert_eq!(op.values.iter().take(2).map(|(key, _)| key.as_str()).collect::<Vec<_>>(),
        vec!["folder_tree", "join_state"]);
}

#[test]
fn partner_resolve_records_bases() {
    let s = Scenario::new(true);
    let log = LogMemory::new(&s.f.git);
    let current = s.f.commit(&[("shared", b"partner change\n"), ("partner", b"p1\n")], Some(&s.p1), "advance\n");
    s.f.update(P1_REF, &current);
    let merged = s.f.tree(&[("shared", b"partner change\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]);
    let after = s.f.merged_base(&merged, &s.zone, &[partner("p1", &current)]);
    assert!(matches!(s.f.join(&log, &s.base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { .. })));
    let tree = s.f.tree(&[("shared", b"resolved\n"), ("zone", b"own\n"), ("partner", b"p1\n")]);
    finish_conflict(&s.f, &log, &tree, &after);
    check_recorded(&s.f, &log, "join-rebase", s.base, after);
}

#[test]
fn plain_resolve_records_bases() {
    let (f, before, zone) = plain_scenario(true);
    let log = LogMemory::new(&f.git);
    assert!(matches!(f.join(&log, &before), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { .. })));
    let tree = f.tree(&[("shared", b"resolved\n"), ("own", b"own\n")]);
    let after = RequestBase { base: zone, partners: vec![] };
    finish_conflict(&f, &log, &tree, &after);
    check_recorded(&f, &log, "join-rebase", before, after);
}

#[test]
fn plain_join_without_known_base_is_not_recorded() {
    let (f, _, _) = plain_scenario(false);
    let log = LogMemory::new(&f.git);
    assert!(matches!(f.join_plain(&log), JoinAnswer::Rebased { .. }));
    assert_eq!(join::recorded_base(&done(&log, "join-rebase")), RecordedBase::NotRecorded);
}
