use crate::after_publish::{
    read_earlier_squash, read_held, read_squash_of, source_behind, AfterPublishError, SquashOfRead,
};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::Oid;

pub(crate) fn read_publishing<G: ?Sized + GitRefs + GitObjects + GitHistory>(
    git: &G,
    zone: &str,
    origin: &Oid,
    tip: &Oid,
    base: &Oid,
) -> Result<SquashOfRead, AfterPublishError> {
    let Some((squash, source)) = read_squash_of(git, origin, tip, zone)? else {
        return Ok(SquashOfRead::Missing);
    };
    let read = read_held(git, zone, &source, tip)?;
    if !matches!(read, SquashOfRead::Found { held: None, .. }) {
        return Ok(read);
    }
    let Some((_, earlier)) = read_earlier_squash(git, zone, &squash, base)? else {
        return Ok(read);
    };
    if !source_behind(git, &source, &earlier)? {
        return Ok(read);
    }
    Ok(SquashOfRead::Superseded { commit: source })
}
