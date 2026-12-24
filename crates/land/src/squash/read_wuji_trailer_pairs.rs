use wuji_api::GitObjects;
use wuji_types::{pick_wuji_trailers, WujiTrailerError, WujiTrailers};

pub(crate) fn read_wuji_trailer_pairs<G: ?Sized + GitObjects>(
    git: &G,
    message: &str,
) -> Result<(Vec<(String, String)>, WujiTrailers), WujiTrailerError> {
    let pairs = git.trailers(message).map_err(WujiTrailerError::Git)?;
    let trailers = pick_wuji_trailers(&pairs).map_err(WujiTrailerError::ChangeId)?;
    Ok((pairs, trailers))
}
