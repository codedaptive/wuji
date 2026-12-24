// codechi:test zut
use super::{refused_checkpoint, Checkpoint::Failed};
use wuji_types::{OpPhase, OpRecord};

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".into(), key: "k".into(), kind: "save-push".into(), actor: "me".into(), at: 1,
        reason: "r".into(), moves: vec![], result: None, phase,
    }
}

#[test]
fn names_what_was_refused() {
    let branch = "refs/heads/req/land/WO-1";
    for (case, refname, found, expected) in [
        ("not a request branch", "refs/heads/main", None, "refs/heads/main is not a request branch"),
        ("open intent", branch, Some(record(OpPhase::Intent)),
            "the op log already holds save-push op-7 for refs/heads/req/land/WO-1, open; nothing was pushed"),
        ("done", branch, Some(record(OpPhase::Done)),
            "the op log already holds save-push op-7 for refs/heads/req/land/WO-1, done; nothing was pushed"),
        ("failed", branch, Some(record(OpPhase::Failed)),
            "the op log already holds save-push op-7 for refs/heads/req/land/WO-1, failed; nothing was pushed"),
    ] {
        assert_eq!(refused_checkpoint(refname, found.as_ref()), Failed { reason: expected.into() }, "{case}");
    }
}
