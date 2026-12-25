use wuji_api::GitObjects;
use wuji_types::{FolderError, HeldFolder, Oid, SNAPSHOT_DIFFERS};

use super::{snapshot_of, Leftover};
use crate::drop_request::gone_snapshot_differs;
use crate::teardown::Teardown;

pub(crate) fn hold_differing<G: GitObjects + ?Sized>(
    git: &G,
    refs: &[(Oid, String)],
    gone: Vec<(String, Teardown)>,
    joined: &mut Vec<Leftover>,
) -> Result<(Vec<Teardown>, Vec<HeldFolder>), FolderError> {
    let mut teardowns = Vec::new();
    let mut held = Vec::new();
    for (branch, teardown) in gone {
        let Some(at) = joined.iter().position(|leftover| leftover.branch == branch) else {
            continue;
        };
        let snap = snapshot_of(&branch, refs).map(|(_, oid)| oid);
        let why = match gone_snapshot_differs(git, true, snap.as_ref(), &joined[at].tip) {
            Ok(false) => {
                teardowns.push(teardown);
                continue;
            }
            Ok(true) => SNAPSHOT_DIFFERS.to_string(),
            Err(FolderError::Git(e)) => e.to_string(),
            Err(e) => return Err(e),
        };
        joined.remove(at);
        held.push(HeldFolder { path: teardown.path, why });
    }
    Ok((teardowns, held))
}
