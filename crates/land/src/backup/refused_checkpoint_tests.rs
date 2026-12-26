// codechi:test zut
use super::refused_checkpoint;
use wuji_types::{BranchPush::Failed, OpPhase, OpRecord};

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".into(), key: "k".into(), kind: "save-push".into(), actor: "me".into(), at: 1,
        reason: "r".into(), moves: vec![], result: None, phase,
    }
}

#[test]
fn names_what_was_refused() {
    let branch = "refs/heads/req/land/WO-1";
    for (case, kind, refname, found, expected) in [
        ("not a branch", "push", "refs/tags/v1", None, "refs/tags/v1 is not a branch"),
        ("open intent", "save-push", branch, Some(record(OpPhase::Intent)),
            "the op log already holds save-push op-7 for refs/heads/req/land/WO-1, open; nothing was pushed"),
        ("done", "save-push", branch, Some(record(OpPhase::Done)),
            "the op log already holds save-push op-7 for refs/heads/req/land/WO-1, done; nothing was pushed"),
        ("failed", "save-push", branch, Some(record(OpPhase::Failed)),
            "the op log already holds save-push op-7 for refs/heads/req/land/WO-1, failed; nothing was pushed"),
        ("push", "push", "refs/heads/feature", Some(record(OpPhase::Intent)),
            "the op log already holds push op-7 for refs/heads/feature, open; nothing was pushed"),
    ] {
        assert_eq!(refused_checkpoint(kind, refname, found.as_ref()), Failed { reason: expected.into() }, "{case}");
    }
}
