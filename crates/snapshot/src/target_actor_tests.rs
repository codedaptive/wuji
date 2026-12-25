// codechi:test zut
use crate::target_actor::target_actor;
use wuji_types::SnapshotTarget;

#[test]
fn target_actor_is_the_actor_of_either_variant() {
    let rows = [
        (
            "request",
            SnapshotTarget::Request {
                zone: "snapshot".to_string(),
                request: "r3".to_string(),
                attempt: None,
                actor: "agent-a".to_string(),
            },
            "agent-a",
        ),
        (
            "checkout",
            SnapshotTarget::Checkout { branch: "refs/heads/feature/x".to_string(), actor: "agent-b".to_string() },
            "agent-b",
        ),
    ];
    for (case, target, expected) in rows {
        assert_eq!(target_actor(&target), expected, "{case}");
    }
}
