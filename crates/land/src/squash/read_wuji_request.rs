//! read_wuji_request: the Wuji-Request trailer of one commit message, the one reader request_commits and
//! read_zone_commits share.
//! No unit test: it runs git (interpret-trailers). tests/squash_zit and tests/squash_part_zit cover it through
//! request_commits and read_zone_commits.

use crate::squash::SquashError;
use gitio::Git;
use oplog::pick_wuji_trailers;

/// The Wuji-Request value in `message`, None when it has none. A failed git run is Git; a malformed Wuji-Change-Id
/// is ChangeId.
pub(crate) fn read_wuji_request(git: &Git, message: &str) -> Result<Option<String>, SquashError> {
    let pairs = git.trailers(message).map_err(SquashError::Git)?;
    Ok(pick_wuji_trailers(&pairs).map_err(SquashError::ChangeId)?.request)
}
