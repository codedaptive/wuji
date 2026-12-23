// codechi:test rit
//! decide_refused_push: every branch with literal ids: a lease at expected (remote at new, at expected, elsewhere and
//! absent), an absent lease, and a lease at a found tip.

use super::{decide_refused_push, PublishError, PushResult};
use crate::origin::HotfixRefusal;
use gitio::{Oid, PushRefusal};

const EXPECTED: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";
const OTHER: &str = "3333333333333333333333333333333333333333";
const FOUND: &str = "5555555555555555555555555555555555555555";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn stale_lease() -> PublishError {
    PublishError::PushRefused { refname: "refs/heads/main".to_string(), refusal: HotfixRefusal::Push(PushRefusal::StaleLease) }
}

#[test]
fn remote_at_new_is_pushed() {
    let decided = decide_refused_push(Some(&oid(NEW)), Some(&oid(EXPECTED)), &oid(NEW), stale_lease());
    assert!(matches!(decided, Ok(PushResult::Pushed)));
}

#[test]
fn remote_at_expected_returns_the_failure_unchanged() {
    let decided = decide_refused_push(Some(&oid(EXPECTED)), Some(&oid(EXPECTED)), &oid(NEW), stale_lease());
    assert!(matches!(
        decided,
        Err(PublishError::PushRefused { ref refname, refusal: HotfixRefusal::Push(PushRefusal::StaleLease) }) if refname == "refs/heads/main"
    ));
}

#[test]
fn remote_at_expected_returns_a_remote_missing_failure_unchanged() {
    let failure = PublishError::RemoteMissing { remote: "origin".to_string(), refname: "refs/heads/main".to_string() };
    let decided = decide_refused_push(Some(&oid(EXPECTED)), Some(&oid(EXPECTED)), &oid(NEW), failure);
    assert!(matches!(
        decided,
        Err(PublishError::RemoteMissing { ref remote, ref refname })
            if remote == "origin" && refname == "refs/heads/main"
    ));
}

#[test]
fn remote_elsewhere_is_moved() {
    let decided = decide_refused_push(Some(&oid(OTHER)), Some(&oid(EXPECTED)), &oid(NEW), stale_lease());
    assert!(matches!(decided, Ok(PushResult::Moved)));
}

#[test]
fn remote_absent_is_moved() {
    let decided = decide_refused_push(None, Some(&oid(EXPECTED)), &oid(NEW), stale_lease());
    assert!(matches!(decided, Ok(PushResult::Moved)));
}

#[test]
fn absent_lease_with_the_remote_absent_returns_the_failure() {
    let decided = decide_refused_push(None, None, &oid(NEW), stale_lease());
    assert!(matches!(
        decided,
        Err(PublishError::PushRefused { ref refname, refusal: HotfixRefusal::Push(PushRefusal::StaleLease) }) if refname == "refs/heads/main"
    ));
}

#[test]
fn lease_at_a_found_tip_decides_from_the_found_tip() {
    let at_found = decide_refused_push(Some(&oid(FOUND)), Some(&oid(FOUND)), &oid(NEW), stale_lease());
    assert!(
        matches!(at_found, Err(PublishError::PushRefused { refusal: HotfixRefusal::Push(PushRefusal::StaleLease), .. })),
        "remote at the found lease: {at_found:?}"
    );
    let at_expected = decide_refused_push(Some(&oid(EXPECTED)), Some(&oid(FOUND)), &oid(NEW), stale_lease());
    assert!(matches!(at_expected, Ok(PushResult::Moved)), "remote at expected: {at_expected:?}");
}
