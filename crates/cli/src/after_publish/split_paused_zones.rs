//! split_paused_zones: the named zones after-publish may move, and those it leaves out because each is paused in
//! its zone folder (SPEC-cli 06, "A paused zone").
//! No sibling test: it runs git and reads the pause file; the integration test
//! crates/cli/tests/across_kits/zone_pause/after_publish_pause.rs (after_publish_reports_and_preserves_a_paused_zone)
//! covers a paused zone left out and its folder untouched.

use std::path::Path;

use gitio::Git;

use super::{after_publish_failure, NamedZone, ZonePauseOutcome};
use crate::report::Report;
use crate::zone_pause::{read_zone_pause, PausedZone};

/// The zones after-publish may move, then the paused ones with their pauses.
type Split = (Vec<NamedZone>, Vec<(String, ZonePauseOutcome)>);

/// `named` split, each list in its order: the zones whose zone folder's git dir holds no wuji-zone-replay.json (or
/// with no zone folder), and each paused zone as Found with its folder and its pause's commit. A git dir git cannot
/// name, or a pause file read_zone_pause refuses, is after_publish_failure's report with the line naming it; nothing
/// has moved then.
pub(crate) fn split_paused_zones(git: &Git, named: Vec<NamedZone>) -> Result<Split, Report> {
    let mut free = Vec::new();
    let mut paused = Vec::new();
    for zone in named {
        match zone_pause(git, zone.folder.as_deref()).map_err(|why| after_publish_failure(vec![why]))? {
            Some(PausedZone { folder, commit, .. }) => {
                paused.push((zone.zone, ZonePauseOutcome::Found { folder, commit }))
            }
            None => free.push(zone),
        }
    }
    Ok((free, paused))
}

/// The pause in `folder`'s git dir; none for no folder.
fn zone_pause(git: &Git, folder: Option<&Path>) -> Result<Option<PausedZone>, String> {
    let Some(folder) = folder else { return Ok(None) };
    let git_dir = git.git_dir(folder).map_err(|_| format!("git could not find the git dir of {}", folder.display()))?;
    read_zone_pause(&git_dir, folder)
}
