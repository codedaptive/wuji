// codechi:test zut
use crate::{Oid, PromoteError, PushRefusal};
use std::path::PathBuf;

#[test]
fn checked_out_names_each_path_in_order_then_says_nothing_was_pushed_or_moved() {
    let rows = [
        (vec![PathBuf::from("/work/main")], "candidate is checked out at /work/main, so moving it would leave that checkout's files behind the branch\nnothing was pushed or moved"),
        (vec![PathBuf::from("/work/a"), PathBuf::from("/work/b")], "candidate is checked out at /work/a, so moving it would leave that checkout's files behind the branch\ncandidate is checked out at /work/b, so moving it would leave that checkout's files behind the branch\nnothing was pushed or moved"),
    ];
    let failures: Vec<_> = rows.into_iter().filter_map(|(paths, text)| {
        let actual = PromoteError::CheckedOut { branch: "candidate".into(), paths: paths.clone() }.to_string();
        (actual != text).then(|| format!("{paths:?}: expected {text:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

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
