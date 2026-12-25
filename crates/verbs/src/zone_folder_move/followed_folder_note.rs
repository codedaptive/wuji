use super::{zone_folder_not_moved, FollowedFolder};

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
