use wuji_api::LogOps;
use wuji_types::{GitError, Oid, OplogError};

use super::{resolution_of_landing, BisectError};

pub fn culprit_resolution<L: ?Sized + LogOps>(log: &L, commit: &Oid) -> Result<Option<Oid>, BisectError> {
    let valued = log.read_valued_log().map_err(|error| match error {
        OplogError::Git(e) => BisectError::Git(e),
        other => BisectError::Git(GitError::refusal(Vec::new(), format!("reading the op log failed: {other}"))),
    })?;
    resolution_of_landing(&valued.records, commit).map_err(BisectError::Git)
}
