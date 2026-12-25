use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use verbs::report::Report;
use verbs::zone_pause::read_zone_pause;
use wuji_system::System;

use super::{failed, Unfinished};
use crate::commit_files::parse_pending_commit;

pub fn read_unfinished(dir: &Path, folder: &Path, zone: &str) -> Result<Vec<Unfinished>, Report> {
    let mut found = Vec::new();
    let path = folder.display();
    if let Some(join) = join::paused_join(&System, dir).map_err(failed)? {
        found.push(Unfinished {
            line: format!(
                "a join is paused at commit {} with conflicted files: {} in {path}",
                join.commit, names(&join.files, ", ")
            ),
            next: format!("cd {path}, then ccwuji resolve"),
        });
    }
    if let Some(pause) = read_zone_pause(&System, dir, folder).map_err(failed)? {
        found.push(Unfinished {
            line: format!(
                "paused replay of zone {zone}: {} conflicted replaying onto origin {} in {path}",
                pause.commit, pause.origin
            ),
            next: format!("cd {path}, then ccwuji resolve --actor <name>"),
        });
    }
    let marker = dir.join("wuji-commit-files-pending");
    let text = match std::fs::read_to_string(&marker) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(found),
        Err(error) => return Err(failed(format!("{}: {error}", marker.display()))),
    };
    let pending = parse_pending_commit(&text).ok_or_else(|| failed(format!("invalid marker {}", marker.display())))?;
    found.push(Unfinished {
        line: format!("a ccwuji commit-files run stopped part way in {path}"),
        next: format!("cd {path}, then ccwuji commit-files {}", names(&pending.paths, " ")),
    });
    Ok(found)
}

fn names(paths: &[PathBuf], separator: &str) -> String {
    paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(separator)
}
