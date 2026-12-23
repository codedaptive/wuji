// codechi:test zut

use wuji_types::{OpPhase, OpRecord, RefMove};

use super::restart_done_check::restart_done_check;
use super::Restarted;
use crate::test_ref_pairs::oid;
use crate::FolderError;

#[test]
fn restart_done_check_requires_the_matching_moves_and_preserved_tip() {
    let old = oid(&"a".repeat(40));
    let start = oid(&"b".repeat(40));
    let done = OpRecord {
        op_id: "one".into(), key: "again".into(), kind: "folder-restart".into(),
        actor: "operator".into(), reason: String::new(), at: 1, phase: OpPhase::Done, result: None,
        moves: vec![
            RefMove { refname: "kept".into(), old: None, new: old.clone() },
            RefMove { refname: "zone".into(), old: Some(old.clone()), new: start.clone() },
        ],
    };
    let mut wrong_old = done.clone();
    wrong_old.moves[1].old = Some(start.clone());
    let mismatch = Some("operation key again already names another operation");
    for (record, id, kept, zone, base, current, refusal) in [
        (done.clone(), "one", "kept", "zone", &start, &start, None),
        (done.clone(), "two", "kept", "zone", &start, &old, None),
        (OpRecord { moves: vec![], ..done.clone() }, "one", "kept", "zone", &start, &old, mismatch),
        (OpRecord { kind: "move".into(), ..done.clone() }, "one", "kept", "zone", &start, &old, mismatch),
        (done.clone(), "one", "other", "zone", &start, &old, mismatch),
        (done.clone(), "one", "kept", "other", &start, &old, mismatch),
        (done.clone(), "one", "kept", "zone", &old, &old, mismatch),
        (wrong_old, "one", "kept", "zone", &start, &old, mismatch),
        (done, "two", "kept", "zone", &start, &start, Some("kept no longer holds the old tip of this restart")),
    ] {
        let result = restart_done_check(record, id, kept.into(), zone, base, |_| Ok(Some(current.clone())));
        match refusal {
            Some(text) => assert!(matches!(&result, Err(FolderError::Plan(e)) if e.reason == text), "{result:?}"),
            None => assert_eq!(result.unwrap(), Restarted {
                old_tip: old.clone(), kept_ref: "kept".into(), new_base: start.clone(), op_id: "one".into(),
            }),
        }
    }
}
