// codechi:test zut
use wuji_types::{BranchPush, Oid, SnapshotTarget};

use super::save_push_plan;

#[test]
fn save_push_plan_names_the_kept_prefix_or_refuses_the_ref() {
    let tip = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let request = SnapshotTarget::Request {
        zone: "cli".to_string(),
        request: "task".to_string(),
        attempt: None,
        actor: "cli/task".to_string(),
    };
    let checkout =
        SnapshotTarget::Checkout { branch: "refs/heads/topic/a".to_string(), actor: "topic/a".to_string() };
    let rows = [
        ("request", &request, "refs/heads/req/cli/task", Ok("refs/wuji/checkpoints/cli/task/")),
        ("no-zone", &request, "refs/heads/req/task", Err("refs/heads/req/task is not a request branch")),
        ("empty-zone", &request, "refs/heads/req//task", Err("refs/heads/req//task is not a request branch")),
        ("empty-request", &request, "refs/heads/req/z/", Err("refs/heads/req/z/ is not a request branch")),
        ("nested", &request, "refs/heads/req/z/r/x", Err("refs/heads/req/z/r/x is not a request branch")),
        ("main", &request, "refs/heads/main", Err("refs/heads/main is not a request branch")),
        ("checkout", &checkout, "refs/heads/topic/a", Ok("refs/wuji/kept/topic/a/")),
    ];
    for (name, target, refname, expected) in rows {
        let expected = expected
            .map(|kept| wuji_types::PushPlan {
                kind: "save-push".to_string(),
                refname: refname.to_string(),
                tip: tip.clone(),
                kept: Some(kept.to_string()),
            })
            .map_err(|reason| BranchPush::Failed { reason: reason.to_string() });
        assert_eq!(save_push_plan(target, refname, &tip), expected, "{name}");
    }
}
