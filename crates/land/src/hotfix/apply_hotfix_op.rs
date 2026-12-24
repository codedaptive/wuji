use crate::hotfix::HotfixRun;
use crate::landing::{landing_applied, PublishError};
use wuji_api::LogOps;
use wuji_types::{Op, ProtectedRef};

const BY: &str = "publish-hotfix";

pub(crate) fn apply_hotfix_op<G: ?Sized, L: ?Sized + LogOps, G2: ?Sized, L2>(
    run: &HotfixRun<'_, G, L, G2, L2>,
    op: &Op,
) -> Result<(), PublishError> {
    let mut protected = vec![ProtectedRef { refname: format!("refs/heads/{}", run.refs.origin_branch), by: BY.into() }];
    if run.follows {
        protected.push(ProtectedRef { refname: format!("refs/heads/{}", run.refs.integration_branch), by: BY.into() });
    }
    landing_applied(run.log.apply_protected(op, &protected)).map_err(PublishError::Land)
}
