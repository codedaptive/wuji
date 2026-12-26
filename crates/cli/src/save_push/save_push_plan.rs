use verbs::context::branch_short_name;
use wuji_types::{BranchPush, Oid, SnapshotTarget};

pub(crate) fn save_push_plan(
    target: &SnapshotTarget,
    refname: &str,
    tip: &Oid,
) -> Result<wuji_types::PushPlan, BranchPush> {
    let kept = match target {
        SnapshotTarget::Request { .. } => {
            let Some((zone, request)) = request_branch_parts(refname) else {
                return Err(BranchPush::Failed { reason: format!("{refname} is not a request branch") });
            };
            format!("refs/wuji/checkpoints/{zone}/{request}/")
        }
        SnapshotTarget::Checkout { .. } => format!("refs/wuji/kept/{}/", branch_short_name(refname)),
    };
    Ok(wuji_types::PushPlan {
        kind: "save-push".to_string(),
        refname: refname.to_string(),
        tip: tip.clone(),
        kept: Some(kept),
    })
}

fn request_branch_parts(refname: &str) -> Option<(&str, &str)> {
    refname
        .strip_prefix("refs/heads/req/")?
        .split_once('/')
        .filter(|(zone, request)| !zone.is_empty() && !request.is_empty() && !request.contains('/'))
}
