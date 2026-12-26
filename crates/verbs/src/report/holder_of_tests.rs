// codechi:test zut
use wuji_types::SnapshotTarget;

use super::Holder;

#[test]
fn each_snapshot_target_has_its_holder() {
    let request = |attempt| SnapshotTarget::Request {
        zone: "core".to_string(),
        request: "fix-1".to_string(),
        attempt,
        actor: "agent-a".to_string(),
    };
    let checkout =
        SnapshotTarget::Checkout { branch: "refs/heads/work-a".to_string(), actor: "work-a".to_string() };
    let rows = [
        ("request", request(None), Holder::Request),
        ("attempt", request(Some(2)), Holder::Request),
        ("checkout", checkout, Holder::Checkout),
    ];
    for (name, target, holder) in rows {
        assert_eq!(Holder::of(&target), holder, "{name}");
    }
}
