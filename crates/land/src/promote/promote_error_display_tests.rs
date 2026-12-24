// codechi:test zut
use super::PromoteError;
use wuji_types::{Oid, PushRefusal};

#[test]
fn refusals_name_the_values_at_issue() {
    let a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let found = Oid::parse(a).unwrap();
    let to = Oid::parse(b).unwrap();
    let rows = [
        (PromoteError::NotProtected { branch: "candidate".into() }, vec!["candidate"]),
        (PromoteError::NoCommit { commit: "bad-revision".into() }, vec!["bad-revision"]),
        (PromoteError::NotForward { found: found.clone(), to: to.clone() }, vec![a, b]),
        (PromoteError::RemoteDiverged { found, to }, vec![a, b]),
        (PromoteError::PushRefused { refname: "refs/heads/candidate".into(), refusal: PushRefusal::Hook },
            vec!["refs/heads/candidate", "Hook"]),
        (PromoteError::PushNotRecorded { op_id: "op-12".into(), pushed: true }, vec!["op-12", "true"]),
        (PromoteError::PushNotRecorded { op_id: "op-13".into(), pushed: false }, vec!["op-13", "false"]),
    ];
    for (error, tokens) in rows {
        let text = error.to_string();
        for token in tokens {
            assert!(text.contains(token), "{token} missing from {text}");
        }
    }
}
