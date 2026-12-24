use crate::squash::read_wuji_trailer_pairs;
use wuji_api::GitObjects;
use wuji_types::{WujiTrailerError, WujiTrailers};

pub(crate) fn read_wuji_trailers<G: ?Sized + GitObjects>(
    git: &G,
    message: &str,
) -> Result<WujiTrailers, WujiTrailerError> {
    read_wuji_trailer_pairs(git, message).map(|(_, trailers)| trailers)
}
