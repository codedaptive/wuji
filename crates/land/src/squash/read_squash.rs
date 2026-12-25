use crate::squash::{read_wuji_trailer_pairs, squash_from_parts};
use wuji_api::GitObjects;
use wuji_types::{Oid, Squash, SquashError, WujiTrailerError};

pub fn read_squash<G: ?Sized + GitObjects>(git: &G, commit: &Oid) -> Result<Squash, SquashError> {
    let message = git.commit_info(commit).map_err(SquashError::Git)?.message;
    let (pairs, picked) = match read_wuji_trailer_pairs(git, &message) {
        Ok((pairs, trailers)) => (pairs, Ok(trailers)),
        Err(WujiTrailerError::Git(error)) => return Err(SquashError::Git(error)),
        Err(WujiTrailerError::ChangeId(error)) => (Vec::new(), Err(error)),
    };
    squash_from_parts(commit.clone(), picked, &pairs, &message)
}
