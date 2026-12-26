use std::path::Path;

pub(crate) fn zone_paths_line(zone: &str, folder: &Path, paths: &[String], paths_changed: bool) -> String {
    let shown = folder.display();
    match paths_changed {
        true => format!("set the zone folder {shown}'s paths to: {}", paths.join(", ")),
        false => format!("the zone folder {shown} already holds zone {zone}'s paths"),
    }
}
