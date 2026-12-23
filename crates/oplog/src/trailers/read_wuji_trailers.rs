use wuji_types::{pick_wuji_trailers, WujiTrailerError, WujiTrailers};

pub fn read_wuji_trailers<G: ?Sized + wuji_api::GitObjects>(git: &G, message: &str) -> Result<WujiTrailers, WujiTrailerError> {
    let pairs = git.trailers(message).map_err(WujiTrailerError::Git)?;
    pick_wuji_trailers(&pairs).map_err(WujiTrailerError::ChangeId)
}
