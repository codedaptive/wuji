// codechi:test zut
use crate::{ContinueLine, Oid};

#[test]
fn continue_line_construction_and_equality() {
    let a = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let b = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let c = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    for (case, replay, not_replayed, other_replay, other_not_replayed, equal) in [
        ("equal lists", vec![a.clone(), b.clone()], vec![c.clone()], vec![a.clone(), b.clone()], vec![c.clone()], true),
        ("moved ids", vec![a.clone(), b.clone()], vec![c.clone()], vec![a.clone()], vec![b.clone(), c.clone()], false),
        ("different order", vec![a.clone(), b.clone()], vec![c.clone()], vec![b.clone(), a.clone()], vec![c.clone()], false),
        ("not_replayed differs only", vec![a.clone()], vec![b.clone()], vec![a.clone()], vec![c.clone()], false),
        ("not_replayed empty against one id", vec![a.clone()], vec![], vec![a.clone()], vec![c.clone()], false),
        ("replay differs only", vec![a.clone()], vec![c.clone()], vec![b.clone()], vec![c.clone()], false),
    ] {
        let line = ContinueLine { replay, not_replayed };
        let other = ContinueLine { replay: other_replay, not_replayed: other_not_replayed };
        assert_eq!(line == other, equal, "{case}");
    }
}
