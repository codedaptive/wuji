use wuji_api::GitHistory;
use crate::pair_overlaps_for::pair_overlaps_for;
use crate::OverlapPair;
use wuji_types::{JoinError, OpenRequest};

pub fn overlap_for<G: ?Sized + GitHistory>(git: &G, requests: &[OpenRequest], name: &str) -> Result<Vec<OverlapPair>, JoinError> {
    let changed = requests
        .iter()
        .map(|r| Ok((r.name.clone(), git.changed_files(&r.base, &r.tip)?)))
        .collect::<Result<Vec<_>, JoinError>>()?;
    Ok(pair_overlaps_for(&changed, name))
}
