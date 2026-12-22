// codechi:test rit
use crate::fixture::{fix, oid, refs, without, Fixture, ACTOR, SQUASH_REF, ZONE, ZONE_REF};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use land::{
    after_publish_settling, land_batch_checked_settling, publish_with_push_judged_recorded, BatchLandAnswer, PublishAnswer,
    PublishOutcome, SquashAnswer, SquashPartAnswer, ZoneRequests,
};
use oplog::{read_op_log, OpPhase};
use join::Receipts;
use land::squash_part_with_commit_hooks_settling;
use std::path::{Path, PathBuf};

#[test]
fn squash_part_reorders_with_settled_receipts() {
    let fx = Fixture::new();
    fx.git(&["checkout", "-q", "--detach", &fx.base]);
    std::fs::write(fx.repo.path.join("receipts.lock"), "base\n").unwrap();
    fx.git(&["add", "receipts.lock"]);
    fx.git(&["commit", "-q", "--amend", "--no-edit"]);
    let base = fx.git(&["rev-parse", "HEAD"]);
    fx.set_ref("refs/heads/main", &base);
    fx.set_ref("refs/heads/integration", &base);
    let commit = |parent: &str, file: &str, content: &str, request: &str| {
        fx.commit(parent, file, content, request);
        std::fs::write(fx.repo.path.join("receipts.lock"), content).unwrap();
        fx.git(&["add", "receipts.lock"]);
        fx.git(&["commit", "-q", "--amend", "--no-edit"]);
        fx.git(&["rev-parse", "HEAD"])
    };
    let c1 = commit(&base, "one", "one\n", "r1");
    let c2 = commit(&c1, "two", "two\n", "r2");
    let c3 = commit(&c2, "three", "three\n", "r3");
    fx.set_ref(ZONE_REF, &c3);
    let part = without(&["r2"]);
    assert_eq!(fx.part(&part), SquashPartAnswer::ReorderConflicted { commit: oid(&c3), request: Some("r3".into()),
        files: vec![PathBuf::from("receipts.lock")] });
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result = squash_part_with_commit_hooks_settling(
        &fx.land_git(),
        &refs(),
        ZONE,
        &part,
        ACTOR,
        None,
        &Receipts(&matcher),
    )
    .unwrap();
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    let SquashPartAnswer::Reordered { squash, zone_old, zone_new } = result.answer else {
        panic!("expected reorder: {:?}", result.answer);
    };
    assert_eq!(zone_old, oid(&c3));
    assert_eq!(fx.ref_of(ZONE_REF), zone_new.to_string());
    assert_eq!(squash.requests, vec!["r1", "r3"]);
}

#[test]
fn without_middle_reorders_records_and_publishes_only_the_taken_work() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    let held = fx.commit(&first, "held", "held\n", "held");
    let later = fx.commit(&held, "later", "later\n", "later");
    fx.set_ref(ZONE_REF, &later);
    let part = without(&["held"]);
    let answer = fx.part(&part);
    let SquashPartAnswer::Reordered { squash, zone_old, zone_new } = answer else { panic!("expected reorder: {answer:?}") };
    assert_eq!(zone_old, oid(&later));
    assert_eq!(fx.ref_of(ZONE_REF), zone_new.to_string());
    assert_eq!(fx.git(&["rev-parse", &format!("{}^{{tree}}", zone_new)]), fx.git(&["rev-parse", &format!("{later}^{{tree}}") ]));
    assert_eq!(fx.git(&["log", "-1", "--format=%s", &zone_new.to_string()]), "held");
    assert_eq!(squash.requests, vec!["one", "later"]);
    assert_eq!(fx.files(&squash.commit.to_string()), vec!["base", "later", "one"]);
    assert_eq!(fx.ref_of(SQUASH_REF), squash.commit.to_string());
    let records = read_op_log(&fx.repo.path.join(".git")).unwrap().records;
    let done: Vec<_> = records.iter().filter(|r| r.kind == "land-squash-part" && r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    let names: Vec<_> = done[0].moves.iter().map(|m| m.refname.as_str()).collect();
    assert_eq!(names[0..2], [SQUASH_REF, ZONE_REF]);
    for old in [&held, &later] {
        let name = format!("refs/wuji/replayed/land/{old}");
        assert!(names.contains(&name.as_str()));
        assert!(!fx.git(&["for-each-ref", "--format=%(objectname)", &name]).is_empty());
    }
    let log = fx.oplog();
    assert_eq!(fx.part(&part), SquashPartAnswer::Squashed(SquashAnswer::Same(squash.clone())));
    assert_eq!(fx.oplog(), log);
    assert_eq!(land_batch_checked_settling(&fx.land_git(), &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap(), BatchLandAnswer::Landed { integration: squash.commit.clone() });
    assert_eq!(publish_with_push_judged_recorded(&fx.land_git(), &refs(), ACTOR, false, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap(), PublishOutcome { answer: PublishAnswer::Published { origin: squash.commit.clone() }, pushed: false });
    let published = ZoneRequests { zone: ZONE.into(), requests: vec![] };
    after_publish_settling(&fx.land_git(), &refs(), &published, &[], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let new_tip = fx.ref_of(ZONE_REF);
    assert_eq!(fx.files(&new_tip), vec!["base", "held", "later", "one"]);
    assert_eq!(fx.git(&["log", "-1", "--format=%s", &new_tip]), "held");
    assert_eq!(fx.git(&["rev-parse", &format!("{new_tip}^")]), squash.commit.to_string());
}

#[test]
fn a_later_request_depending_on_held_work_conflicts_without_writes() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    let held = fx.commit(&first, "shared", "held\n", "held");
    let later = fx.commit(&held, "shared", "later\n", "later");
    fx.set_ref(ZONE_REF, &later);
    let refs = fx.refs_snapshot();
    let log = fx.oplog();
    assert_eq!(fx.part(&without(&["held"])), SquashPartAnswer::ReorderConflicted { commit: oid(&later), request: Some("later".into()), files: vec![PathBuf::from("shared")] });
    assert_eq!(fx.refs_snapshot(), refs);
    assert_eq!(fx.oplog(), log);
}

#[test]
fn successive_fixes_reorder_beside_the_source_and_keep_the_change_id() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &first);
    let prior = fx.squash();
    let later = fx.commit(&first, "later", "later\n", "later");
    let fix1 = fx.commit(&later, "fix1", "fix1\n", "fix1");
    fx.set_ref(ZONE_REF, &fix1);
    let answer = fx.part(&fix("fix1"));
    let SquashPartAnswer::Reordered { squash: first_fix, zone_new, .. } = answer else { panic!("expected reorder: {answer:?}") };
    assert_eq!(first_fix.change_id, prior.change_id);
    assert_eq!(first_fix.requests, vec!["one", "fix1"]);
    assert_eq!(fx.files(&first_fix.commit.to_string()), vec!["base", "fix1", "one"]);
    assert_eq!(fx.git(&["log", "-1", "--format=%s", &zone_new.to_string()]), "later");
    let fix2 = fx.commit(&zone_new.to_string(), "fix2", "fix2\n", "fix2");
    fx.set_ref(ZONE_REF, &fix2);
    let answer = fx.part(&fix("fix2"));
    let SquashPartAnswer::Reordered { squash: second_fix, zone_new, .. } = answer else { panic!("expected reorder: {answer:?}") };
    assert_eq!(second_fix.change_id, prior.change_id);
    assert_eq!(second_fix.requests, vec!["one", "fix1", "fix2"]);
    assert_eq!(fx.files(&second_fix.commit.to_string()), vec!["base", "fix1", "fix2", "one"]);
    assert_eq!(fx.git(&["log", "-1", "--format=%s", &zone_new.to_string()]), "later");
}
