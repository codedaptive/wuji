// codechi:test zut
use crate::snapshot_ref_name;
use crate::{SnapshotError, SnapshotTarget};

fn target(zone: &str, request: &str, attempt: Option<u32>) -> SnapshotTarget {
    SnapshotTarget::Request {
        zone: zone.to_string(),
        request: request.to_string(),
        attempt,
        actor: "agent-a".to_string(),
    }
}

fn checkout(branch: &str) -> SnapshotTarget {
    SnapshotTarget::Checkout { branch: branch.to_string(), actor: "agent-a".to_string() }
}

fn refusal_of(target: &SnapshotTarget) -> String {
    match snapshot_ref_name(target) {
        Err(SnapshotError::BadTarget { reason }) => reason,
        other => panic!("expected BadTarget, got {other:?}"),
    }
}

fn refusal(zone: &str, request: &str, attempt: Option<u32>) -> String {
    refusal_of(&target(zone, request, attempt))
}

#[test]
fn names_the_zone_and_request_ref() {
    assert_eq!(snapshot_ref_name(&target("snapshot", "r1", None)).unwrap(), "refs/wuji/snap/snapshot/r1");
}

#[test]
fn names_the_attempt_trysnap_ref() {
    assert_eq!(
        snapshot_ref_name(&target("snapshot", "r1", Some(3))).unwrap(),
        "refs/wuji/trysnap/snapshot/r1/3"
    );
}

#[test]
fn names_the_largest_attempt_in_decimal() {
    assert_eq!(
        snapshot_ref_name(&target("snapshot", "r1", Some(u32::MAX))).unwrap(),
        "refs/wuji/trysnap/snapshot/r1/4294967295"
    );
}

#[test]
fn refuses_an_empty_zone_naming_it() {
    assert!(refusal("", "r1", None).contains("zone"));
}

#[test]
fn refuses_a_zone_with_a_slash_naming_it_and_its_text() {
    let reason = refusal("snap/shot", "r1", None);
    assert!(reason.contains("zone"));
    assert!(reason.contains("snap/shot"));
}

#[test]
fn refuses_an_empty_request_naming_it() {
    assert!(refusal("snapshot", "", None).contains("request"));
}

#[test]
fn refuses_a_request_with_a_slash_naming_it_and_its_text() {
    let reason = refusal("snapshot", "r/1", None);
    assert!(reason.contains("request"));
    assert!(reason.contains("r/1"));
}

#[test]
fn refuses_an_empty_zone_with_an_attempt_naming_it() {
    assert!(refusal("", "r1", Some(3)).contains("zone"));
}

#[test]
fn refuses_a_zone_with_a_slash_with_an_attempt_naming_it_and_its_text() {
    let reason = refusal("snap/shot", "r1", Some(3));
    assert!(reason.contains("zone"));
    assert!(reason.contains("snap/shot"));
}

#[test]
fn refuses_an_empty_request_with_an_attempt_naming_it() {
    assert!(refusal("snapshot", "", Some(3)).contains("request"));
}

#[test]
fn refuses_a_request_with_a_slash_with_an_attempt_naming_it_and_its_text() {
    let reason = refusal("snapshot", "r/1", Some(3));
    assert!(reason.contains("request"));
    assert!(reason.contains("r/1"));
}

#[test]
fn refuses_attempt_zero_naming_it_and_its_value() {
    assert!(refusal("snapshot", "r1", Some(0)).contains("attempt 0"));
}

#[test]
fn names_a_checkout_ref_from_its_branch() {
    assert_eq!(snapshot_ref_name(&checkout("refs/heads/main")).unwrap(), "refs/wuji/checkout-snap/main");
}

#[test]
fn names_a_checkout_ref_whose_branch_holds_a_slash() {
    assert_eq!(
        snapshot_ref_name(&checkout("refs/heads/feature/login")).unwrap(),
        "refs/wuji/checkout-snap/feature/login"
    );
}

#[test]
fn refuses_an_empty_checkout_branch_naming_it() {
    assert!(refusal_of(&checkout("")).contains("branch"));
}

#[test]
fn refuses_a_checkout_branch_without_refs_heads_naming_it_and_its_text() {
    let reason = refusal_of(&checkout("refs/tags/v1"));
    assert!(reason.contains("branch"));
    assert!(reason.contains("refs/tags/v1"));
}

#[test]
fn refuses_refs_heads_alone_naming_the_branch() {
    assert!(refusal_of(&checkout("refs/heads/")).contains("branch"));
}
