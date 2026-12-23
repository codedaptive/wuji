// codechi:test rit
use crate::fixture::{refs, Fixture, ACTOR, ID, RECEIPT};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use join::Receipts;
use wuji_system::System;
use land::{
    back_out, commit_files_with_commit_hooks, land_batch_checked_settling, publish_with_push_judged_recorded, BackOutAnswer, BatchLandAnswer, CommitFilesAnswer,
    PublishAnswer, Squash,
};
use oplog::{ChangeId, OpPhase};
use std::path::{Path, PathBuf};

#[test]
fn named_commit_is_published_without_the_unnamed_edit() {
    let (fx, squash, git) = Fixture::landed();
    fx.receipt();
    std::fs::write(fx.folder.join("a.txt"), "uncommitted\n").unwrap();
    let before = oplog::read_op_log(&fx.common).unwrap().records;
    let CommitFilesAnswer::Committed { commit } = commit_files_with_commit_hooks(&git, &System, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap() else {
        panic!("named receipt must be committed");
    };
    assert_eq!(fx.branch("integration"), commit);
    fx.assert_commit(&commit, &squash.commit);
    assert_eq!(std::fs::read_to_string(fx.folder.join("a.txt")).unwrap(), "uncommitted\n");
    let after = oplog::read_op_log(&fx.common).unwrap().records;
    assert_eq!(after.len(), before.len() + 2);
    assert_eq!(fx.phases(), vec![OpPhase::Intent, OpPhase::Done]);
    assert_eq!(fx.state(), Some(fx.state_text(&squash.commit, &commit, None)));
    assert_eq!(publish_with_push_judged_recorded(&git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: commit.clone() });
    assert_eq!(fx.branch("main"), commit);
    assert_eq!(fx.remote.read_ref("refs/heads/main").unwrap(), Some(commit));
}

#[test]
fn back_out_drops_the_landing_and_named_commit() {
    let (fx, squash, git) = Fixture::landed();
    fx.receipt();
    let CommitFilesAnswer::Committed { commit } = commit_files_with_commit_hooks(&git, &System, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap() else {
        panic!("named receipt must be committed");
    };
    fx.assert_commit(&commit, &squash.commit);
    assert_eq!(back_out(&git, &refs(), ACTOR).unwrap(), BackOutAnswer::BackedOut { change_id: ChangeId::parse(ID).unwrap() });
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.state(), None);
}

#[test]
fn append_after_commit_files_uses_the_named_commit_as_parent() {
    let (fx, first, git) = Fixture::landed();
    fx.receipt();
    let CommitFilesAnswer::Committed { commit } = commit_files_with_commit_hooks(&git, &System, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap() else {
        panic!("named receipt must be committed");
    };
    let id = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
    let message = format!("other squash\n\nWuji-Change-Id: {id}\nWuji-Zone: other\nWuji-Request: r1\n");
    let second = Squash {
        commit: crate::plain_git::commit(&fx.git, &fx.git.commit_info(&first.commit).unwrap().tree, std::slice::from_ref(&fx.base), &message),
        change_id: ChangeId::parse(id).unwrap(), source: fx.base.clone(), requests: vec!["r1".into()],
    };
    let answer = land_batch_checked_settling(&fx.git, &refs(), &second, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap();
    assert!(matches!(answer, BatchLandAnswer::Landed { .. }), "{answer:?}");
    let BatchLandAnswer::Landed { integration } = answer else { unreachable!() };
    assert_eq!(fx.git.commit_info(&integration).unwrap().parents, vec![commit.clone(), second.commit.clone()]);
    assert_eq!(fx.state(), Some(format!("{{\"origin_at_start\":\"{}\",\"landings\":[{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{}\",\"integration\":\"{commit}\"}},{{\"change_id\":\"{id}\",\"zone\":\"other\",\"squash\":\"{}\",\"integration\":\"{integration}\"}}]}}\n", fx.base, first.commit, second.commit)));
}
