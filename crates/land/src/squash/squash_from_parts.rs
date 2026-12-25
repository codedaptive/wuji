use crate::squash::squash_message_requests;
use wuji_types::{
    squash_of_value, ChangeIdError, Oid, Squash, SquashError, WujiTrailers, WUJI_CHANGE_ID_KEY, WUJI_SQUASH_OF_KEY,
};

pub(crate) fn squash_from_parts(
    commit: Oid,
    picked: Result<WujiTrailers, ChangeIdError>,
    trailers: &[(String, String)],
    message: &str,
) -> Result<Squash, SquashError> {
    let missing = |trailer: &str| SquashError::TrailerMissing { commit: commit.clone(), trailer: trailer.to_string() };
    let malformed = |trailer: &str, value: String| SquashError::TrailerMalformed {
        commit: commit.clone(),
        trailer: trailer.to_string(),
        value,
    };
    let change_id = match picked {
        Ok(trailers) => trailers.change_id.ok_or_else(|| missing(WUJI_CHANGE_ID_KEY))?,
        Err(ChangeIdError::Malformed { text, .. }) => return Err(malformed(WUJI_CHANGE_ID_KEY, text)),
        Err(e) => return Err(SquashError::ChangeId(e)),
    };
    let value = squash_of_value(trailers).ok_or_else(|| missing(WUJI_SQUASH_OF_KEY))?;
    let source = Oid::parse(value).map_err(|_| malformed(WUJI_SQUASH_OF_KEY, value.to_string()))?;
    let requests =
        squash_message_requests(message).ok_or_else(|| SquashError::RequestsMalformed { commit: commit.clone() })?;
    Ok(Squash { commit, change_id, source, requests })
}
