// codechi:test zit
use crate::fixture::{refs, tree, Fixture, ACTOR, ID_A, ID_B};
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::{back_out_batch, read_landing_batch};
use oplog_memory::LogMemory;
use std::path::PathBuf;
use wuji_api::{GitObjects, LogOps};
use wuji_types::{BatchBackOutAnswer, BatchLandAnswer, BatchMember, ChangeId, MergeTreeOutcome, Oid, OpPhase, Settled, Squash};

const ID_C: &str = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";

fn squash(fx: &Fixture, zone: &str, id: &str, file: &str, content: &str) -> Squash {
    fx.squash_zone(&fx.base, &[("a.txt", "base\n"), (file, content)], id, zone)
}

fn seed(fx: &Fixture, members: &[(&str, &str, &Squash, &Oid)]) {
    let entries = members.iter().map(|(id, zone, squash, integration)| format!("{{\"change_id\":\"{id}\",\"zone\":\"{zone}\",\"squash\":\"{}\",\"integration\":\"{integration}\"}}", squash.commit)).collect::<Vec<_>>();
    fx.write_state(&format!("{{\"origin_at_start\":\"{}\",\"landings\":[{}]}}\n", fx.base, entries.join(",")));
    fx.set_branch("integration", members.last().unwrap().3);
}

#[test]
fn read_landing_batch_names_the_members_in_landing_order() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let a = squash(&fx, "alpha", ID_A, "a1", "a\n");
    let b = squash(&fx, "beta", ID_B, "b1", "b\n");
    let first = BatchMember { change_id: ChangeId::parse(ID_A).unwrap(), zone: "alpha".into() };
    let second = BatchMember { change_id: ChangeId::parse(ID_B).unwrap(), zone: "beta".into() };
    assert_eq!(read_landing_batch(&fx.git, &fx.fs).unwrap(), None);
    assert_eq!(fx.land(&log, &join, &a).unwrap(), BatchLandAnswer::Landed { integration: a.commit.clone() });
    assert_eq!(read_landing_batch(&fx.git, &fx.fs).unwrap(), Some(vec![first.clone()]));
    assert!(matches!(fx.land(&log, &join, &b).unwrap(), BatchLandAnswer::Landed { .. }));
    assert_eq!(read_landing_batch(&fx.git, &fx.fs).unwrap(), Some(vec![first, second]));
    assert_eq!(back_out_batch(&fx.git, &log, &fx.fs, &refs(), ACTOR).unwrap(), BatchBackOutAnswer::BackedOut { change_id: ChangeId::parse(ID_B).unwrap(), change_ids: vec![ChangeId::parse(ID_A).unwrap(), ChangeId::parse(ID_B).unwrap()] });
    assert_eq!(read_landing_batch(&fx.git, &fx.fs).unwrap(), None);
}

#[test]
fn read_landing_batch_answers_git_when_the_common_dir_cannot_be_found() {
    let fx = Fixture::new();
    fx.git.fail_once("common_dir", wuji_types::GitError::refusal(vec![], "common dir unavailable"));
    assert!(matches!(read_landing_batch(&fx.git, &fx.fs), Err(wuji_types::LandingStateError::Git { path, .. }) if path == PathBuf::from("/repo")));
}

#[test]
fn three_zones_append_in_order() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let a = squash(&fx, "alpha", ID_A, "a1", "a\n");
    let b = squash(&fx, "beta", ID_B, "b1", "b\n");
    let c = squash(&fx, "gamma", ID_C, "c1", "c\n");
    let BatchLandAnswer::Landed { integration: ia } = fx.land(&log, &join, &a).unwrap() else { panic!("expected landing") };
    let BatchLandAnswer::Landed { integration: ib } = fx.land(&log, &join, &b).unwrap() else { panic!("expected landing") };
    let BatchLandAnswer::Landed { integration: ic } = fx.land(&log, &join, &c).unwrap() else { panic!("expected landing") };
    assert_eq!(ia, a.commit);
    for (commit, parent, member, files, message) in [
        (&ib, &ia, &b, &[("a.txt", "base\n"), ("a1", "a\n"), ("b1", "b\n")][..], format!("land {ID_B} (beta)\n")),
        (&ic, &ib, &c, &[("a.txt", "base\n"), ("a1", "a\n"), ("b1", "b\n"), ("c1", "c\n")][..], format!("land {ID_C} (gamma)\n")),
    ] {
        let info = fx.git.commit_info(commit).unwrap();
        assert_eq!(info.parents, vec![parent.clone(), member.commit.clone()]);
        assert_eq!(info.tree, tree(&fx.git, files));
        assert_eq!(info.message, message);
    }
    assert_eq!(fx.branch("integration"), ic);
    assert_eq!(read_landing_batch(&fx.git, &fx.fs).unwrap().unwrap().iter().map(|m| m.zone.as_str()).collect::<Vec<_>>(), vec!["alpha", "beta", "gamma"]);
}

#[test]
fn conflict_keeps_batch_and_next_zone_can_append() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let a = squash(&fx, "alpha", ID_A, "shared", "first\n");
    let b = squash(&fx, "beta", ID_B, "shared", "second\n");
    let c = squash(&fx, "gamma", ID_C, "other", "third\n");
    let BatchLandAnswer::Landed { integration: ia } = fx.land(&log, &join, &a).unwrap() else { panic!("expected landing") };
    let before = fx.landing_json();
    let records = log.read_op_log().unwrap().records;
    join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer: MergeTreeOutcome::Conflicted { tree: tree(&fx.git, &[("a.txt", "base\n"), ("shared", "first\n")]), files: vec![PathBuf::from("shared")] }, settled: vec![] })));
    assert_eq!(fx.land(&log, &join, &b).unwrap(), BatchLandAnswer::Conflicted { files: vec![PathBuf::from("shared")] });
    assert_eq!(fx.branch("integration"), ia);
    assert_eq!(fx.landing_json(), before);
    assert_eq!(log.read_op_log().unwrap().records, records);
    assert!(matches!(fx.land(&log, &join, &c).unwrap(), BatchLandAnswer::Landed { .. }));
    assert_eq!(read_landing_batch(&fx.git, &fx.fs).unwrap().unwrap().iter().map(|m| m.zone.as_str()).collect::<Vec<_>>(), vec!["alpha", "gamma"]);
}

#[test]
fn duplicate_zone_reports_its_member_and_changes_nothing() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let a = squash(&fx, "alpha", ID_A, "a1", "a\n");
    let b = squash(&fx, "alpha", ID_B, "b1", "b\n");
    fx.land(&log, &join, &a).unwrap();
    let before = fx.landing_json();
    let records = log.read_op_log().unwrap().records;
    assert_eq!(fx.land(&log, &join, &b).unwrap(), BatchLandAnswer::ZoneInBatch { zone: "alpha".into(), change_id: ChangeId::parse(ID_A).unwrap() });
    assert_eq!(fx.branch("integration"), a.commit);
    assert_eq!(fx.landing_json(), before);
    assert_eq!(log.read_op_log().unwrap().records, records);
}

macro_rules! batch_repeat_or_busy {
    ($name:ident, $off_tip:expr) => {
    #[test]
    fn $name() {
        let off_tip = $off_tip;
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let a = squash(&fx, "alpha", ID_A, "a1", "a\n");
        let b = squash(&fx, "beta", ID_B, "b1", "b\n");
        let c = squash(&fx, "gamma", ID_C, "c1", "c\n");
        seed(&fx, &[(ID_A, "alpha", &a, &a.commit), (ID_B, "beta", &b, &b.commit)]);
        if off_tip { fx.set_branch("integration", &c.commit); }
        let before = fx.landing_json();
        let answer = if off_tip { fx.land(&log, &join, &c).unwrap() } else { fx.land(&log, &join, &a).unwrap() };
        let expected = if off_tip { BatchLandAnswer::Busy { change_id: ChangeId::parse(ID_B).unwrap() } } else { BatchLandAnswer::Landed { integration: a.commit.clone() } };
        assert_eq!(answer, expected);
        assert_eq!(fx.branch("integration"), if off_tip { c.commit } else { b.commit });
        assert_eq!(fx.landing_json(), before);
        assert!(log.read_op_log().unwrap().records.is_empty());
    }
    };
}

batch_repeat_or_busy!(off_tip_is_busy_with_newest_member, true);
batch_repeat_or_busy!(repeat_earlier_member_returns_its_own_commit, false);

#[test]
fn back_out_restores_origin_for_every_member() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let a = squash(&fx, "alpha", ID_A, "a1", "a\n");
    let b = squash(&fx, "beta", ID_B, "b1", "b\n");
    let c = squash(&fx, "gamma", ID_C, "c1", "c\n");
    seed(&fx, &[(ID_A, "alpha", &a, &a.commit), (ID_B, "beta", &b, &b.commit), (ID_C, "gamma", &c, &c.commit)]);
    assert_eq!(back_out_batch(&fx.git, &log, &fx.fs, &refs(), ACTOR).unwrap(), BatchBackOutAnswer::BackedOut { change_id: ChangeId::parse(ID_C).unwrap(), change_ids: [ID_A, ID_B, ID_C].map(|id| ChangeId::parse(id).unwrap()).to_vec() });
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(log.read_op_log().unwrap().records.iter().filter(|r| r.kind == "land-back-out" && r.phase == OpPhase::Done).count(), 1);
}
