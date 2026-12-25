use crate::squash::{read_tip, squash_base};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{LandRefs, Oid, SquashError};

pub(crate) fn squash_bounds<G: ?Sized + GitRefs + GitHistory>(
    git: &G,
    refs: &LandRefs,
    zone: &str,
) -> Result<(Oid, Oid, Oid), SquashError> {
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch))?;
    let source = read_tip(git, &format!("refs/heads/zone/{zone}"))?;
    let base = squash_base(git, &origin, &source)?;
    Ok((origin, source, base))
}
