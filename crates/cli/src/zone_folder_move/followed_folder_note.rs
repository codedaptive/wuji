//! followed_folder_note: the line a zone-moving verb adds for the zone folder it followed (follow_zone_folder), and
//! for a folder not moved its next; the caller decides how that next is used. after_publish_report takes its
//! partner-merge line from here, so that text lives once.

use super::{zone_folder_not_moved, FollowedFolder};

/// The line and, for a folder not moved, the next. The caller decides how the next is used: join_report and
/// restore_report put it in place of the verb's next and make the owner the zone's coordinator; follow_answer's
/// refusal path puts it first in the refusal's next and sets the same owner.
/// Brought: zone_folder_not_moved's line and next, None for NoFolder, AtTip and Moved. OnMerge: `left <path>: on a
/// partner merge for a run; ccwuji folder refresh brings it to the tip` with no next (SPEC-cli 06: no refusal).
/// Err(why), a worktree list git cannot give (follow_zone_folder, or restore's follow_zone_folders on a moved-on
/// zone ref) or a zone ref git cannot read (follow_zone_folders): `zone folder of zone <zone> not moved: <why>`, next
/// `once git answers again, run ccwuji folder refresh --actor <name> in zone <zone>'s folder`: refresh requires
/// --actor (SPEC-cli 01, "Actor" and "Output"), and this note has no folder path to name.
pub fn followed_folder_note(zone: &str, followed: &Result<FollowedFolder, String>) -> Option<(String, Option<String>)> {
    match followed {
        Ok(FollowedFolder::Brought(outcome)) => {
            zone_folder_not_moved(zone, outcome).map(|(line, next)| (line, Some(next)))
        }
        Ok(FollowedFolder::OnMerge(path)) => Some((
            format!(
                "left {}: on a partner merge for a run; ccwuji folder refresh brings it to the tip",
                path.display()
            ),
            None,
        )),
        Err(why) => Some((
            format!("zone folder of zone {zone} not moved: {why}"),
            Some(format!("once git answers again, run ccwuji folder refresh --actor <name> in zone {zone}'s folder")),
        )),
    }
}
