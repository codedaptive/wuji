// codechi:test zit
mod support;
mod nothing_to_join;
mod commit_tree;
mod author_name;
mod author_email;
mod author_date;
mod recorded_base;
mod empty_names;
mod partner_side;
mod set_partners;
mod resolve_keeps_partners;
mod partner_first;
mod release;
mod partner_order;
mod partner_remerge_order;
use support::*;
use author_name::AUTHOR_NAME;
use author_email::AUTHOR_EMAIL;
use author_date::AUTHOR_DATE;
use wuji_types::{
    BaseJoinAnswer, JoinAnswer, LeftPartner, PartnerMerge, OpBase, RequestBase, ResolvedBase, OpPhase, Receipts,
    RefMove,
};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitHistory, GitObjects, GitRefs, LogOps};

#[test]
fn partner_merge_is_deterministic_and_omits_ancestors() {
    let f = Fixture::new();
    let root = f.commit(&[("common", b"base\n")], None, "root\n");
    let zone = f.commit(&[("common", b"base\n"), ("zone", b"z\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("common", b"base\n"), ("one", b"1\n")], Some(&root), "p1\n");
    let p2 = f.commit(&[("common", b"base\n"), ("two", b"2\n")], Some(&root), "p2\n");
    f.update(ZONE_REF, &zone); f.update(P1_REF, &p1); f.update(P2_REF, &p2);
    let partners = vec![partner("p1", &p1), partner("p2", &p2)];
    let result = f.merge(&zone, &partners);
    assert_eq!(f.merge(&zone, &partners), result);
    assert_eq!(result.partners, partners);
    assert_eq!(f.git.commit_info(&result.base).unwrap().parents, vec![zone.clone(), p1.clone(), p2.clone()]);
    let author_line = format!("{AUTHOR_NAME} <{AUTHOR_EMAIL}> {AUTHOR_DATE}");
    assert_eq!(f.header(&result.base, "author "), Some(author_line.clone()));
    assert_eq!(f.header(&result.base, "committer "), Some(author_line));
    assert_eq!(f.git.commit_info(&result.base).unwrap().tree,
        f.tree(&[("common", b"base\n"), ("zone", b"z\n"), ("one", b"1\n"), ("two", b"2\n")]));
    let dropped = f.merge(&zone, &[partner("already", &root), partner("p1", &p1)]);
    assert_eq!(dropped.partners, vec![partner("p1", &p1)]);
    assert_eq!(f.git.commit_info(&dropped.base).unwrap().parents, vec![zone.clone(), p1]);
    assert_eq!(f.merge(&zone, &[partner("already", &root), partner("equal", &zone)]),
        RequestBase { base: zone, partners: vec![] });
}

#[test]
fn partner_merge_conflict_refuses_without_moving_refs_or_writing_state() {
    let f = Fixture::new();
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"partner\n")], Some(&root), "p1\n");
    f.update(ZONE_REF, &zone); f.update(P1_REF, &p1);
    let before = f.refs();
    assert_eq!(join::make_partner_merge_settling(&f.git, &zone, &[partner("p1", &p1)], &Receipts(&|_: &Path| false)).unwrap().answer,
        PartnerMerge::Conflicted { zone: "p1".into(), files: vec![PathBuf::from("shared")] });
    assert_eq!(f.refs(), before); assert!(!f.state_exists());
}

#[test]
fn unchanged_base_joins_own_commits_to_zone_in_one_operation() {
    let s = Scenario::new(false);
    let log = LogMemory::new(&s.f.git);
    let before = log.read_op_log().unwrap().records;
    let BaseJoinAnswer::ZoneJoined { zone_ref, request_ref, from, request_from, to } = s.f.join(&log, &s.base)
        else { panic!("expected ZoneJoined") };
    assert_eq!(zone_ref, ZONE_REF); assert_eq!(request_ref, REQUEST_REF);
    assert_eq!(from, s.zone); assert_eq!(request_from, s.request);
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(to.clone()));
    assert_eq!(s.f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    let info = s.f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![s.zone.clone()]);
    assert!(!s.f.git.is_ancestor(&s.base.base, &to).unwrap());
    assert_eq!(info.tree, s.f.tree(&[("shared", b"base\n"), ("zone", b"own\n")]));
    let records = log.read_op_log().unwrap().records;
    let done: Vec<_> = records[before.len()..].iter().filter(|r| r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1); assert_eq!(done[0].kind, "join-zone-request");
    assert_eq!(done[0].moves, vec![
        RefMove { refname: ZONE_REF.into(), old: Some(s.zone.clone()), new: to.clone() },
        RefMove { refname: REQUEST_REF.into(), old: Some(s.request.clone()), new: to.clone() },
    ]);
    assert_eq!(s.f.join(&log, &s.base), BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref: ZONE_REF.into(), request_tip: to }));
    assert_eq!(log.read_op_log().unwrap().records.len(), records.len());
}

#[test]
fn moved_partner_rebases_or_refuses_conflicting_partners() {
    for conflict in [false, true] {
        let s = Scenario::new(false);
        let log = LogMemory::new(&s.f.git);
        let zone = if conflict {
            let zone = s.f.commit(&[("shared", b"zone change\n"), ("zone", b"zone\n")], Some(&s.zone), "zone advance\n");
            s.f.update(ZONE_REF, &zone); zone
        } else { s.zone.clone() };
        let shared: &[u8] = if conflict { b"partner change\n" } else { b"base\n" };
        let current = s.f.commit(&[("shared", shared), ("partner", b"p1 advanced\n")], Some(&s.p1), "partner advance\n");
        s.f.update(P1_REF, &current);
        let before = s.f.refs();
        let answer = s.f.join(&log, &s.base);
        if conflict {
            assert_eq!(answer, BaseJoinAnswer::PartnersConflicted { zone: "p1".into(), files: vec![PathBuf::from("shared")] });
            assert_eq!(s.f.refs(), before); assert!(!s.f.state_exists());
        } else {
            let BaseJoinAnswer::Rebased { request_ref, from, to, base } = answer else { panic!("expected Rebased") };
            assert_eq!(request_ref, REQUEST_REF); assert_eq!(from, s.request);
            assert_eq!(base.partners, vec![partner("p1", &current)]);
            assert_eq!(s.f.git.commit_info(&base.base).unwrap().parents, vec![zone.clone(), current]);
            let replayed = s.f.git.commit_info(&to).unwrap();
            assert_eq!(replayed.parents, vec![base.base]);
            assert_eq!(replayed.tree, s.f.tree(&[("shared", b"base\n"), ("zone", b"own\n"), ("partner", b"p1 advanced\n")]));
            assert_eq!(s.f.git.read_ref(REQUEST_REF).unwrap(), Some(to));
            assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(zone));
        }
    }
}

#[test]
fn moved_partner_replay_conflict_resolves_with_new_base() {
    let s = Scenario::new(true);
    let log = LogMemory::new(&s.f.git);
    let current = s.f.commit(&[("shared", b"partner change\n"), ("partner", b"p1\n")], Some(&s.p1), "partner advance\n");
    s.f.update(P1_REF, &current);
    let merge_tree = s.f.tree(&[("shared", b"partner change\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]);
    let expected = s.f.merged_base(&merge_tree, &s.zone, &[partner("p1", &current)]);
    let before = s.f.refs();
    assert!(matches!(s.f.join(&log, &s.base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { commit, files, .. })
        if commit == s.request && files == vec![PathBuf::from("shared")]));
    assert_eq!(s.f.refs(), before);
    let tree = s.f.tree(&[("shared", b"resolved\n"), ("zone", b"own\n"), ("partner", b"p1\n")]);
    let first = s.f.resolve(&log, &tree);
    assert!(matches!(first, (JoinAnswer::FilesWritten { .. }, None)));
    s.f.write_folder_file("shared", b"resolved\n");
    let (answer, base) = s.f.resolve(&log, &tree);
    let JoinAnswer::Rebased { request_ref, from, to, .. } = answer else { panic!("expected resolved rebase") };
    assert_eq!(request_ref, REQUEST_REF); assert_eq!(from, s.request);
    assert_eq!(base, Some(ResolvedBase { base: expected.clone(), left_partners: vec![] }));
    let replayed = s.f.git.commit_info(&to).unwrap();
    assert_eq!(replayed.parents, vec![expected.base]);
    assert_eq!(replayed.tree, s.f.tree(&[("shared", b"resolved\n"), ("zone", b"own\n"), ("partner", b"p1\n")]));
    assert_eq!(s.f.git.read_ref(REQUEST_REF).unwrap(), Some(to));
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(s.zone));
}

#[test]
fn unchanged_base_resolve_conflicting_on_the_rebuilt_merge_leaves_the_partners() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"partner\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let base = f.merged_base(&f.tree(&[("shared", b"merged\n"), ("zone", b"zone\n")]),
        &zone, &[partner("p1", &p1)]);
    let request = f.commit(&[("shared", b"request\n"), ("zone", b"zone\n"), ("partner", b"resolved\n")],
        Some(&base.base), "own\n");
    f.place(&zone, &request);
    let refs = f.refs();
    assert!(matches!(f.join(&log, &base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { commit, files, .. })
        if commit == request && files == vec![PathBuf::from("shared")]));
    assert_eq!(f.refs(), refs);
    let tree = f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"resolved\n")]);
    let first = f.resolve(&log, &tree);
    assert!(matches!(first, (JoinAnswer::FilesWritten { .. }, None)));
    f.write_folder_file("shared", b"resolved\n");
    f.write_folder_file("partner", b"resolved\n");
    let (answer, answered_base) = f.resolve(&log, &tree);
    let JoinAnswer::Rebased { request_ref, from, to, .. } = answer else { panic!("expected resolved rebase") };
    assert_eq!(request_ref, REQUEST_REF); assert_eq!(from, request);
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone.clone()));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![zone.clone()]);
    assert_eq!(f.git.commit_info(&to).unwrap().tree,
        f.tree(&[("shared", b"resolved\n"), ("zone", b"zone\n"), ("partner", b"resolved\n")]));
    assert_eq!(answered_base, Some(ResolvedBase {
        base: RequestBase { base: zone.clone(), partners: vec![] },
        left_partners: vec![LeftPartner { zone: "p1".into(), files: vec![PathBuf::from("partner")] }],
    }));
    assert_eq!(wuji_types::recorded_base(&done(&log, "join-rebase")), OpBase::Recorded {
        before: base, after: RequestBase { base: zone, partners: vec![] },
    });
}

#[test]
fn no_partners_returns_the_plain_join_fast_forward_answer() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let zone = f.commit(&[("file", b"zone\n")], None, "zone\n");
    let request = f.commit(&[("file", b"request\n")], Some(&zone), "request\n");
    f.place(&zone, &request);
    let expected = JoinAnswer::FastForwarded { zone_ref: ZONE_REF.into(), from: zone.clone(), to: request.clone() };
    let actual = f.join(&log, &RequestBase { base: zone.clone(), partners: vec![] });
    assert_eq!(actual, BaseJoinAnswer::Plain(expected.clone()));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(request.clone()));
    let other = Fixture::new();
    let other_log = LogMemory::new(&other.git);
    let other_zone = other.commit(&[("file", b"zone\n")], None, "zone\n");
    let other_request = other.commit(&[("file", b"request\n")], Some(&other_zone), "request\n");
    other.place(&other_zone, &other_request);
    assert_eq!(other.join_plain(&other_log), expected);
}
