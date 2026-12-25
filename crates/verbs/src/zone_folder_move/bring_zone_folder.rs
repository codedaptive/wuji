use std::path::Path;

use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::OpRecord;

use super::{move_zone_folder, zone_values, ZoneFolderOutcome};
use crate::config::Config;

pub fn bring_zone_folder<G>(
    git: &G,
    config: &Config,
    records: &[OpRecord],
    zone: &str,
    folder: &Path,
) -> ZoneFolderOutcome
where
    G: GitFolder + GitObjects + GitRefs + ?Sized,
{
    let failed = |why: String| ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why };
    let zone_ref = format!("refs/heads/zone/{zone}");
    match git.read_ref(&zone_ref) {
        Ok(Some(tip)) => move_zone_folder(git, config, folder, &zone_values(records, &zone_ref, &tip), &tip),
        Ok(None) => failed(format!("{zone_ref} does not exist")),
        Err(_) => failed(format!("git could not read {zone_ref}")),
    }
}
