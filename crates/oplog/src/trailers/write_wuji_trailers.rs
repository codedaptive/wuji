use wuji_types::{GitError};

use wuji_types::{wuji_trailer_pairs, WujiTrailers};

pub fn write_wuji_trailers<G: ?Sized + wuji_api::GitObjects>(git: &G, message: &str, trailers: &WujiTrailers) -> Result<String, GitError> {
    git.with_trailers(message, &wuji_trailer_pairs(trailers))
}
