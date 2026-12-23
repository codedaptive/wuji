// codechi:test zut
use crate::{Oid, OpPhase, OpResult, OplogError, RecoveryDecision, RefMove};

#[test]
fn recovery_outcome() {
    let a = Oid::parse(&"a".repeat(40)).unwrap();
    let b = Oid::parse(&"b".repeat(40)).unwrap();
    let first = RefMove { refname: "refs/heads/z".into(), old: None, new: a.clone() };
    let second = RefMove { refname: "refs/heads/a".into(), old: None, new: b.clone() };
    for (decision, expected) in [
        (RecoveryDecision::Done, Ok((OpPhase::Done, OpResult::Moved))),
        (
            RecoveryDecision::Failed(vec![(first.clone(), None), (second.clone(), Some(a.clone()))]),
            Ok((OpPhase::Failed, OpResult::NotMoved {
                refs: vec![("refs/heads/z".into(), None), ("refs/heads/a".into(), Some(a))],
            })),
        ),
        (
            RecoveryDecision::Mixed(vec![(first.clone(), None), (second.clone(), Some(b.clone()))]),
            Err(("op-1", "key-2", vec![(first, None), (second, Some(b))])),
        ),
    ] {
        let result = crate::recovery_outcome(decision, "op-1", "key-2");
        match (result, expected) {
            (Ok(pair), Ok(want)) => assert_eq!(pair, want),
            (Err(OplogError::Mixed { op_id, key, refs }), Err(want)) => {
                assert_eq!((op_id.as_str(), key.as_str(), refs), want);
            }
            other => panic!("{other:?}"),
        }
    }
}
