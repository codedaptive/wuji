use crate::landing::read_landing_state;
use crate::squash::{read_prior_squash, squash_ref};
use crate::squash_part::read_fix_held;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo};
use wuji_types::{Oid, SquashError, SquashPart, SquashPartAnswer, SquashPartError};

pub(crate) fn check_squash_out<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    zone: &str,
    part: &SquashPart,
    origin: &Oid,
    tip: &Oid,
) -> Result<Result<Option<Oid>, SquashPartAnswer>, SquashPartError> {
    let prior = read_prior_squash(git, &squash_ref(zone), origin)?;
    if let Some(prior) = &prior {
        let common = git.common_dir().map_err(SquashError::Git)?;
        let state = read_landing_state(fs, &common).map_err(SquashPartError::State)?;
        if let Some(member) = state.as_ref().and_then(|state| state.member(&prior.commit)) {
            let change_id = member.change_id.clone();
            return Ok(Err(SquashPartAnswer::Landing { commit: prior.commit.clone(), change_id }));
        }
    }
    match (part, prior) {
        (SquashPart::Without { .. }, _) => Ok(Ok(None)),
        (SquashPart::Fix { .. }, Some(prior)) if !prior.in_origin => {
            Ok(read_fix_held(git, zone, &prior.commit, tip)?.map(Some))
        }
        (SquashPart::Fix { .. }, _) => Ok(Err(SquashPartAnswer::NoSquashOut)),
    }
}
