// codechi:test zut
use crate::snapshot_trailers::snapshot_trailers;
use wuji_types::SnapshotTarget;

#[test]
fn request_then_zone() {
    let target = SnapshotTarget::Request {
        zone: "snapshot".to_string(),
        request: "r1".to_string(),
        attempt: None,
        actor: "agent-a".to_string(),
    };
    assert_eq!(
        snapshot_trailers(&target),
        vec![
            ("Wuji-Request".to_string(), "r1".to_string()),
            ("Wuji-Zone".to_string(), "snapshot".to_string()),
        ]
    );
}

#[test]
fn checkout_has_no_trailers() {
    let target =
        SnapshotTarget::Checkout { branch: "refs/heads/feature/x".to_string(), actor: "agent-a".to_string() };
    assert_eq!(snapshot_trailers(&target), Vec::<(String, String)>::new());
}
