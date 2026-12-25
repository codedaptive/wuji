// codechi:test zut
use verbs::report::ExitCode;
use wuji_types::SnapshotTarget;

use super::request_of_target;

#[test]
fn a_request_target_gives_its_names_and_a_checkout_target_fails() {
    let request = SnapshotTarget::Request {
        zone: "core".to_string(),
        request: "fix-1".to_string(),
        attempt: Some(2),
        actor: "harness".to_string(),
    };
    assert_eq!(request_of_target(&request, "save"), Ok(("core", "fix-1", "harness")));
    let checkout =
        SnapshotTarget::Checkout { branch: "refs/heads/work-a".to_string(), actor: "work-a".to_string() };
    let report = request_of_target(&checkout, "save").unwrap_err();
    assert_eq!((report.verb.as_str(), report.exit), ("save", ExitCode::Failure));
    assert_eq!(report.lines, ["refs/heads/work-a is a checkout's branch, which has no zone or request"]);
}
