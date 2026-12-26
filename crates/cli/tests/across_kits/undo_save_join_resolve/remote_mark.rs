use super::fixture::*;
use crate::support::{with_land_log, with_store, REQUEST};
use land::push_branch;
use testkit::{raw_git, RawGitOpts};
use wuji_types::{BranchPush, Oid, OpPhase, PushPlan};

fn checkpoint(w: &World, tip: &Oid) {
    let remote = w.s.f.root.join("checkpoint.git");
    let remote = remote.to_str().unwrap();
    raw_git(&w.s.f.root, &["init", "-q", "--bare", remote], &RawGitOpts::default());
    let plan = PushPlan {
        kind: "save-push".to_string(),
        refname: REQUEST.to_string(),
        tip: tip.clone(),
        kept: Some("refs/wuji/checkpoints/core/task/".to_string()),
    };
    assert_eq!(
        with_land_log(&w.s.f.git, |log| push_branch(&w.s.f.git, log, remote, plan, "core/task")),
        BranchPush::Pushed { id: tip.clone(), kept: None }
    );
    assert!(with_store(&w.s.f.common, oplog::read_marked_log_in).unwrap().records.iter().any(|r| {
        r.remote.as_deref() == Some(remote) && r.record.phase == OpPhase::Done
            && r.record.moves.iter().any(|m| m.refname == REQUEST && m.new == *tip)
    }));
}

#[test]
fn undo_skips_a_remote_checkpoint_of_the_request_ref() {
    let w = World::new();
    let saved = w.s.f.save_topic();
    let target = done(&w, "save").pop().unwrap();
    checkpoint(&w, &saved);

    let report = ours(&w, &["undo"], 0, "undone");
    assert_eq!(report.text("undone_op"), target.op_id);
    assert_eq!(w.s.f.head(), w.s.f.base);
    let undo = assert_one_undo(&w, &target, &saved, &w.s.f.base);
    assert_eq!(report.text("undo_op"), undo.op_id);
}

#[test]
fn status_finds_a_pending_join_move_past_a_remote_checkpoint() {
    let w = World::new();
    let (old, new, _) = w.s.f.pending_rebase();
    index_at(&w, &w.s.f.request, &old);
    checkpoint(&w, &new);

    let report = ours(&w, &["status"], 0, "stalled");
    assert_eq!(report.text("stalled_from"), old.as_str());
    assert_eq!(report.text("stalled_to"), new.as_str());
}
