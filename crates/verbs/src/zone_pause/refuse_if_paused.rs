use wuji_api::{FileSystem, FoldersOps, GitFolder, GitRepo};

use super::{find_paused_zone, resolve_in_next, zone_paused_refusal};
use crate::report::{failure_report, Report};

pub fn refuse_if_paused<G, F>(
    git: &G,
    folders: &F,
    fs: &dyn FileSystem,
    verb: &str,
    zone: &str,
    nothing: &str,
) -> Result<(), Report>
where
    G: GitFolder + GitRepo + ?Sized,
    F: FoldersOps + ?Sized,
{
    match find_paused_zone(git, folders, fs, zone) {
        Ok(None) => Ok(()),
        Ok(Some(paused)) => {
            Err(zone_paused_refusal(verb, zone, &paused.folder, nothing, &resolve_in_next(&paused.folder)))
        }
        Err(why) => Err(failure_report(verb, &why)),
    }
}
