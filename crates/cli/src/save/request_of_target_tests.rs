// codechi:test zut
use std::path::Path;

use verbs::report::{ExitCode, Report};
use wuji_types::SnapshotTarget;

use super::request_of_target;

#[test]
fn a_request_target_gives_its_names_and_a_checkout_target_is_refused_by_its_kind() {
    let request = SnapshotTarget::Request {
        zone: "core".to_string(),
        request: "fix-1".to_string(),
        attempt: Some(2),
        actor: "harness".to_string(),
    };
    assert_eq!(request_of_target(&request, Path::new("/w/fix-1"), "save"), Ok(("core", "fix-1", "harness")));
    let checkout =
        SnapshotTarget::Checkout { branch: "refs/heads/work-a".to_string(), actor: "work-a".to_string() };
    assert_eq!(
        request_of_target(&checkout, Path::new("/w/a"), "save"),
        Err(Report {
            verb: "save".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["/w/a is a Wuji checkout, which has no zone, request or attempt".to_string()],
            owner: None,
            next: "widen, narrow or remove it, or run its own verbs".to_string(),
            fields: Vec::new(),
        })
    );
}
