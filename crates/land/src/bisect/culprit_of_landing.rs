use wuji_types::{Culprit, CulpritError, Oid, WujiTrailerError, WujiTrailers};

pub(crate) fn culprit_of_landing(
    commit: &Oid,
    parents: &[Oid],
    trailers_of: impl FnOnce(&Oid) -> Result<WujiTrailers, WujiTrailerError>,
) -> Result<Culprit, CulpritError> {
    let squash = match parents {
        [_] => commit,
        [_, squash] => squash,
        _ => return Err(CulpritError::NotALanding { commit: commit.clone(), parents: parents.len() }),
    };
    let trailers = trailers_of(squash).map_err(CulpritError::Trailers)?;
    Ok(Culprit { commit: commit.clone(), change_id: trailers.change_id, zone: trailers.zone })
}
