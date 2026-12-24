use crate::landing::LandError;
use crate::squash::{read_wuji_trailers, Squash};
use wuji_api::GitObjects;

pub(crate) fn squash_zone<G: ?Sized + GitObjects>(git: &G, squash: &Squash) -> Result<String, LandError> {
    let info = git.commit_info(&squash.commit).map_err(LandError::Git)?;
    read_wuji_trailers(git, &info.message)
        .map_err(LandError::Trailers)?
        .zone
        .ok_or_else(|| LandError::NoZone { commit: squash.commit.clone() })
}
