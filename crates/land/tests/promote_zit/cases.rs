// codechi:test zit
use crate::fixture::{protected, refs, Fixture, ACTOR, CANDIDATE};
use land::{promote, PromoteError, Promoted};
use oplog::{read_marked_log, undo, OpCaller, OpPhase, OplogError, ProtectedRef};

#[test]
fn first_promote_creates_both_and_records_both_steps() {
    let fx = Fixture::new();
    assert_eq!(fx.promote(&fx.c1).unwrap(), Promoted::Moved { from: None, to: fx.c1.clone(), pushed: true });
    assert_eq!(fx.local(), Some(fx.c1.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c1.clone()));
    let records = read_marked_log(&fx.common).unwrap().records;
    let steps: Vec<_> = records.iter().filter(|r| r.record.kind == "promote-push" || r.record.kind == "promote")
        .map(|r| (r.record.kind.as_str(), r.record.phase, r.remote.as_deref())).collect();
    assert_eq!(steps, vec![("promote-push", OpPhase::Intent, Some("origin")), ("promote-push", OpPhase::Done, Some("origin")), ("promote", OpPhase::Intent, None), ("promote", OpPhase::Done, None)]);
}

#[test]
fn forward_promote_moves_both() {
    let fx = Fixture::new();
    fx.promote(&fx.c1).unwrap();
    assert_eq!(fx.promote(&fx.c2).unwrap(), Promoted::Moved { from: Some(fx.c1.clone()), to: fx.c2.clone(), pushed: true });
    assert_eq!(fx.local(), Some(fx.c2.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c2.clone()));
}

#[test]
fn held_ancestor_and_tip_write_no_record() {
    let fx = Fixture::new();
    fx.promote(&fx.c2).unwrap();
    for commit in [&fx.c1, &fx.c2] {
        let before = fx.records().len();
        assert_eq!(fx.promote(commit).unwrap(), Promoted::Held { to: commit.clone() });
        assert_eq!(fx.records().len(), before, "{commit}");
        assert_eq!(fx.local(), Some(fx.c2.clone()));
        assert_eq!(fx.remote_tip(), Some(fx.c2.clone()));
    }
}

#[test]
fn side_commit_is_not_forward() {
    let fx = Fixture::new();
    fx.promote(&fx.c2).unwrap();
    let before = fx.records().len();
    assert!(matches!(fx.promote(&fx.side), Err(PromoteError::NotForward { found, to }) if found == fx.c2 && to == fx.side));
    assert_eq!(fx.records().len(), before);
    assert_eq!(fx.local(), Some(fx.c2.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c2.clone()));
}

#[test]
fn diverged_remote_refuses_before_moving() {
    let fx = Fixture::new();
    fx.promote(&fx.base).unwrap();
    fx.set_remote(&fx.side);
    let before = fx.records().len();
    assert!(matches!(fx.promote(&fx.c2), Err(PromoteError::RemoteDiverged { found, to }) if found == fx.side && to == fx.c2));
    assert_eq!(fx.local(), Some(fx.base.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.side.clone()));
    assert_eq!(fx.records().len(), before);
}

#[test]
fn remote_behind_is_pushed_without_a_local_move() {
    let fx = Fixture::new();
    fx.promote(&fx.c2).unwrap();
    fx.set_remote(&fx.c1);
    assert_eq!(fx.promote(&fx.c2).unwrap(), Promoted::Pushed { from: Some(fx.c1.clone()), to: fx.c2.clone() });
    assert_eq!(fx.local(), Some(fx.c2.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c2.clone()));
}

#[test]
fn invalid_branch_and_commit_write_nothing() {
    for (branch, commit, not_protected) in [("other", "HEAD", true), ("candidate", "no-such-commit-wuji", false)] {
        let fx = Fixture::new();
        let before = fx.records().len();
        let result = promote(&fx.git, &refs(), &protected(), branch, commit, ACTOR);
        if not_protected {
            assert!(matches!(result, Err(PromoteError::NotProtected { branch: found }) if found == branch));
        } else {
            assert!(matches!(result, Err(PromoteError::NoCommit { commit: found }) if found == commit));
        }
        assert_eq!(fx.records().len(), before);
        assert_eq!(fx.local(), None);
        assert_eq!(fx.remote_tip(), None);
    }
}

#[test]
fn undo_cannot_move_promoted_branch_backward() {
    let fx = Fixture::new();
    fx.promote(&fx.c1).unwrap();
    fx.promote(&fx.c2).unwrap();
    let caller = OpCaller { key: "undo-promote".into(), actor: ACTOR.into(), reason: "test".into() };
    let protected = [ProtectedRef { refname: CANDIDATE.into(), by: "promote".into() }];
    let result = undo(&fx.git, &fx.common, &[CANDIDATE.into()], &caller, &protected);
    assert!(matches!(result, Err(OplogError::Protected { refname, current, new, by }) if refname == CANDIDATE && current == Some(fx.c2.clone()) && new == fx.c1 && by == "promote"));
    assert_eq!(fx.local(), Some(fx.c2.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c2.clone()));
}
