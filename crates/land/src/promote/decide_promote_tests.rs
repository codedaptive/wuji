use super::{decide_promote, PromoteError, PromotePlan};
use gitio::Oid;

#[test]
fn local_and_remote_moves_follow_ancestry() {
    let a = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let b = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let c = Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap();
    let d = Oid::parse("dddddddddddddddddddddddddddddddddddddddd").unwrap();
    let absent = (None, false, true);
    let behind = (Some(&a), false, true);
    let equal = (Some(&b), true, true);
    let ahead = (Some(&c), true, false);
    let apart = (Some(&d), false, false);
    let rows = [
        ("held", ahead, equal, Ok((false, false))),
        ("forward", behind, behind, Ok((true, true))),
        ("create both", absent, absent, Ok((true, true))),
        ("create locally", absent, ahead, Ok((true, false))),
        ("create remotely", equal, absent, Ok((false, true))),
        ("push only", ahead, behind, Ok((false, true))),
        ("move only", behind, equal, Ok((true, false))),
        ("not forward", apart, behind, Err(("local", &d, &b))),
        ("diverged", behind, apart, Err(("remote", &d, &b))),
        ("local first", apart, (Some(&c), false, false), Err(("local", &d, &b))),
    ];
    for (name, (old, lh, lb), (found, rh, rb), expected) in rows {
        let result = decide_promote(old, found, &b, lh, lb, rh, rb);
        let actual = match &result {
            Ok(PromotePlan { move_local, push }) => Ok((*move_local, *push)),
            Err(PromoteError::NotForward { found, to }) => Err(("local", found, to)),
            Err(PromoteError::RemoteDiverged { found, to }) => Err(("remote", found, to)),
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(actual, expected, "{name}");
    }
}
