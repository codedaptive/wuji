use wuji_api::GitHistory;
use crate::pair_overlaps::pair_overlaps;
use crate::OverlapPair;
use wuji_types::{JoinError, OpenRequest};

pub fn overlap<G: ?Sized + GitHistory>(git: &G, requests: &[OpenRequest]) -> Result<Vec<OverlapPair>, JoinError> {
    let changed = requests
        .iter()
        .map(|r| Ok((r.name.clone(), git.changed_files(&r.base, &r.tip)?)))
        .collect::<Result<Vec<_>, JoinError>>()?;
    Ok(pair_overlaps(&changed))
}
