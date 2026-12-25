// codechi:test zit
use super::commit_tree::committer;
use super::support::*;
use wuji_types::{
    BaseJoinAnswer, JoinAnswer, LeftPartner, PartnerName, OpBase, RequestBase, ResolvedBase, GitError, JoinRunError,
    Oid, OpPhase, OplogError, Receipts, RefMove,
};
use oplog_memory::LogMemory;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use system_memory::Method;
use wuji_api::{GitObjects, GitRefs, LogOps};

fn paused_unchanged(f: &Fixture, log: &Log<'_>) -> (Oid, Oid, RequestBase, Oid, Oid) {
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let base = f.merged_base(&f.tree(&[("shared", b"merged\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]),
        &zone, &[partner("p1", &p1)]);
    let request = f.commit(&[("shared", b"request\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("own", b"own\n")],
        Some(&base.base), "own\n");
    f.place(&zone, &request);
    assert!(matches!(f.join(log, &base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { files, .. })
        if files == vec![PathBuf::from("shared")]));
    let tree = f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("own", b"own\n")]);
    assert!(matches!(f.resolve(log, &tree), (JoinAnswer::FilesWritten { .. }, None)));
    f.write_folder_file("shared", b"resolved\n");
    (zone, p1, base, request, tree)
}

fn unchanged_scenario(f: &Fixture, log: &Log<'_>) -> (Oid, Oid, RequestBase, Oid, Oid, Option<ResolvedBase>) {
    let (zone, p1, base, request, tree) = paused_unchanged(f, log);
    let (answer, answered) = f.resolve(log, &tree);
    let JoinAnswer::Rebased { to, .. } = answer else { panic!("expected resolved rebase: {answer:?}") };
    (zone, p1, base, request, to, answered)
}

#[test]
fn unchanged_resolve_puts_the_resolved_work_on_the_rebuilt_merge() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let (zone, p1, base, request, to, answered) = unchanged_scenario(&f, &log);
    let rebuilt = f.merged_base(&f.tree(&[("shared", b"base\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]),
        &zone, &[partner("p1", &p1)]);
    assert_eq!(answered, Some(ResolvedBase { base: rebuilt.clone(), left_partners: vec![] }));
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![rebuilt.base.clone()]);
    assert_eq!(info.tree, f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("own", b"own\n")]));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone));
    let op = done(&log, "join-rebase");
    assert_eq!(wuji_types::recorded_base(&op), OpBase::Recorded { before: base, after: rebuilt });
    assert_eq!(op.record.moves, vec![RefMove { refname: REQUEST_REF.into(), old: Some(request), new: to }]);
}

#[test]
fn next_join_with_unchanged_inputs_after_the_resolve_is_zone_joined() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let (zone, p1, _, _, _, answered) = unchanged_scenario(&f, &log);
    let rebuilt = f.merged_base(&f.tree(&[("shared", b"base\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]),
        &zone, &[partner("p1", &p1)]);
    let answer = f.join(&log, &answered.unwrap().base);
    assert!(matches!(&answer, BaseJoinAnswer::ZoneJoined { .. }), "{answer:?}");
    let BaseJoinAnswer::ZoneJoined { from, to: joined, .. } = answer else { unreachable!() };
    assert_eq!(from, zone);
    let info = f.git.commit_info(&joined).unwrap();
    assert_eq!(info.parents, vec![zone.clone()]);
    assert_eq!(info.tree, f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("own", b"own\n")]));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(joined));
    assert_eq!(wuji_types::recorded_base(&done(&log, "join-zone-request")), OpBase::Recorded {
        before: rebuilt, after: RequestBase { base: zone, partners: vec![] },
    });
}

#[test]
fn partner_moved_after_the_resolve_remerges_onto_its_new_side() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let (zone, p1, _, _, _, answered) = unchanged_scenario(&f, &log);
    let previous = answered.unwrap().base;
    let moved = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n"), ("extra", b"extra\n")], Some(&p1), "advance\n");
    f.update(P1_REF, &moved);
    let answer = f.join(&log, &previous);
    assert!(matches!(&answer, BaseJoinAnswer::Rebased { .. }), "{answer:?}");
    let BaseJoinAnswer::Rebased { to, base: new, .. } = answer else { unreachable!() };
    assert_eq!(new.partners, vec![partner("p1", &moved)]);
    assert_eq!(f.git.commit_info(&new.base).unwrap().parents, vec![zone, moved]);
    assert_ne!(new.base, previous.base);
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![new.base]);
    assert_eq!(info.tree, f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("own", b"own\n"), ("extra", b"extra\n")]));
}

#[test]
fn zone_moved_after_the_resolve_remerges_onto_the_new_zone_tip() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let (zone, p1, _, _, _, answered) = unchanged_scenario(&f, &log);
    let previous = answered.unwrap().base;
    let zone_next = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n"), ("later", b"later\n")],
        Some(&zone), "advance zone\n");
    f.update(ZONE_REF, &zone_next);
    let answer = f.join(&log, &previous);
    assert!(matches!(&answer, BaseJoinAnswer::Rebased { .. }), "{answer:?}");
    let BaseJoinAnswer::Rebased { to, base: new, .. } = answer else { unreachable!() };
    assert_eq!(new.partners, vec![partner("p1", &p1)]);
    assert_eq!(f.git.commit_info(&new.base).unwrap().parents, vec![zone_next.clone(), p1]);
    assert_ne!(new.base, previous.base);
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![new.base]);
    assert_eq!(info.tree, f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("own", b"own\n"), ("later", b"later\n")]));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone_next));
}

#[test]
fn resolve_resumed_after_a_kill_answers_the_rebuilt_merge() {
    for row in ["before", "after"] {
        let f = Fixture::new();
        let log = LogMemory::new(&f.git);
        let (zone, p1, base, request, tree) = paused_unchanged(&f, &log);
        let rebuilt = f.merged_base(&f.tree(&[("shared", b"base\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]),
            &zone, &[partner("p1", &p1)]);
        match row {
            "before" => log.fail_once("apply_with_values", OplogError::Git(GitError::refusal(vec![], "op refused"))),
            "after" => f.files.fail_once(Method::RemoveFile, Error::from(ErrorKind::PermissionDenied)),
            _ => unreachable!(),
        }
        let error = join::resolve_on_base_settling(
            &f.git, &log, &*f.files, top(), &tree, ACTOR, &Receipts(&|_: &Path| false),
        ).unwrap_err();
        assert!(match row {
            "before" => matches!(error, JoinRunError::Oplog(_)),
            "after" => matches!(error, JoinRunError::StateRemove { .. }),
            _ => false,
        }, "{row}: unexpected error: {error:?}");
        let (answer, answered) = f.resolve(&log, &tree);
        let JoinAnswer::Rebased { from, to, .. } = answer else { panic!("{row}: expected rebase: {answer:?}") };
        assert_eq!(from, request, "{row}");
        assert_eq!(answered, Some(ResolvedBase { base: rebuilt.clone(), left_partners: vec![] }), "{row}");
        assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![rebuilt.base.clone()], "{row}");
        assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()), "{row}");
        assert!(!f.state_exists(), "{row}");
        let op = done(&log, "join-rebase");
        assert_eq!(wuji_types::recorded_base(&op), OpBase::Recorded { before: base, after: rebuilt }, "{row}");
        assert_eq!(op.record.moves, vec![RefMove { refname: REQUEST_REF.into(), old: Some(request), new: to }], "{row}");
        assert_eq!(log.read_valued_log().unwrap().records.iter()
            .filter(|op| op.record.kind == "join-rebase" && op.record.phase == OpPhase::Done).count(), 1, "{row}");
    }
}

#[test]
fn partner_the_moved_zone_holds_is_dropped_and_resolve_answers_the_paused_base() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n")], Some(&root), "partner\n");
    let p2 = f.commit(&[("shared", b"base\n"), ("two", b"p2\n")], Some(&root), "partner two\n");
    f.update(P1_REF, &p1); f.update(P2_REF, &p2);
    let base = f.merge(&zone, &[partner("p1", &p1), partner("p2", &p2)]);
    let request = f.commit(&[("shared", b"request\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("two", b"p2\n")],
        Some(&base.base), "own\n");
    f.place(&zone, &request);
    let zone2 = f.commit_tree(&f.tree(&[("shared", b"zone two\n"), ("zone", b"zone\n"), ("two", b"p2\n")]),
        &[zone, p2], "zone advance\n", &committer());
    f.update(ZONE_REF, &zone2);
    assert!(matches!(f.join(&log, &base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { files, .. })
        if files == vec![PathBuf::from("shared")]));
    let tree = f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"p1\n"), ("two", b"p2\n")]);
    assert!(matches!(f.resolve(&log, &tree), (JoinAnswer::FilesWritten { .. }, None)));
    f.write_folder_file("shared", b"resolved\n");
    let (answer, answered) = f.resolve(&log, &tree);
    let JoinAnswer::Rebased { to, .. } = answer else { panic!("expected resolved rebase: {answer:?}") };
    let expected = f.merged_base(&f.tree(&[("shared", b"zone two\n"), ("zone", b"zone\n"),
        ("partner", b"p1\n"), ("two", b"p2\n")]), &zone2, &[partner("p1", &p1)]);
    assert_eq!(answered, Some(ResolvedBase { base: expected.clone(), left_partners: vec![] }));
    assert_eq!(f.git.commit_info(&expected.base).unwrap().parents, vec![zone2, p1]);
    assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![expected.base]);
}

#[test]
fn rebuilt_merge_conflicting_leaves_the_partners_then_the_named_join_is_partners_conflicted() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"base\n"), ("lock", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"base\n"), ("lock", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"base\n"), ("lock", b"partner\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let record = f.merged_base(&f.tree(&[("shared", b"merged\n"), ("lock", b"zone\n")]), &zone, &[partner("p1", &p1)]);
    let request = f.commit(&[("shared", b"request\n"), ("lock", b"zone\n"), ("own", b"own\n")], Some(&record.base), "own\n");
    f.place_real(&zone, &request);
    assert!(matches!(f.join_with(&log, &record, &[]).answer, BaseJoinAnswer::Plain(JoinAnswer::Conflicted { files, .. })
        if files == vec![PathBuf::from("shared")]));
    let tree = f.tree(&[("shared", b"resolved\n"), ("lock", b"zone\n"), ("own", b"own\n")]);
    assert!(matches!(f.resolve(&log, &tree), (JoinAnswer::FilesWritten { .. }, None)));
    f.write_folder_file("shared", b"resolved\n");
    let (answer, answered) = f.resolve(&log, &tree);
    let JoinAnswer::Rebased { to, .. } = answer else { panic!("expected resolved rebase: {answer:?}") };
    let after = RequestBase { base: zone.clone(), partners: vec![] };
    assert_eq!(answered, Some(ResolvedBase {
        base: after.clone(), left_partners: vec![LeftPartner { zone: "p1".into(), files: vec![PathBuf::from("lock")] }],
    }));
    assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![zone]);
    assert_eq!(f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to));
    assert_eq!(wuji_types::recorded_base(&done(&log, "join-rebase")), OpBase::Recorded { before: record, after: after.clone() });
    let before = f.refs();
    let names = [PartnerName { zone: "p1".into(), request: None }];
    assert_eq!(f.join_with(&log, &after, &names).answer,
        BaseJoinAnswer::PartnersConflicted { zone: "p1".into(), files: vec![PathBuf::from("lock")] });
    assert_eq!(f.refs(), before);
    assert!(!f.state_exists());
}

#[test]
fn remerge_that_dropped_every_partner_resolves_onto_the_zone_with_none() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let base = f.merge(&zone, &[partner("p1", &p1)]);
    let request = f.commit(&[("shared", b"request\n"), ("zone", b"zone\n"), ("partner", b"p1\n")],
        Some(&base.base), "own\n");
    f.place(&zone, &request);
    let zone2 = f.commit_tree(&f.tree(&[("shared", b"zone two\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]),
        &[zone, p1], "zone advance\n", &committer());
    f.update(ZONE_REF, &zone2);
    assert!(matches!(f.join(&log, &base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { files, .. })
        if files == vec![PathBuf::from("shared")]));
    let tree = f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]);
    assert!(matches!(f.resolve(&log, &tree), (JoinAnswer::FilesWritten { .. }, None)));
    f.write_folder_file("shared", b"resolved\n");
    let (answer, answered) = f.resolve(&log, &tree);
    let JoinAnswer::Rebased { to, .. } = answer else { panic!("expected resolved rebase: {answer:?}") };
    let after = RequestBase { base: zone2.clone(), partners: vec![] };
    assert_eq!(answered, Some(ResolvedBase { base: after.clone(), left_partners: vec![] }));
    assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![zone2]);
    assert_eq!(wuji_types::recorded_base(&done(&log, "join-rebase")), OpBase::Recorded { before: base, after });
}
