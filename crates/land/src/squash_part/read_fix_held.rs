use crate::after_publish::{read_held, SquashOfRead};
use crate::squash::read_squash;
use crate::squash_part::squash_part_error_from_read;
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{Oid, SquashPartAnswer, SquashPartError};

pub(crate) fn read_fix_held<G: ?Sized + GitRefs + GitObjects + GitHistory>(
    git: &G,
    zone: &str,
    squash: &Oid,
    tip: &Oid,
) -> Result<Result<Oid, SquashPartAnswer>, SquashPartError> {
    let squash_of = read_squash(git, squash)?.source;
    match read_held(git, zone, &squash_of, tip).map_err(squash_part_error_from_read)? {
        SquashOfRead::Found { held: Some(held), .. } => Ok(Ok(held)),
        _ => Ok(Err(SquashPartAnswer::SourceNotInZone { squash_of })),
    }
}
