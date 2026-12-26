use std::path::Path;

use super::restricted_tool::restricted_tool;

pub(super) fn lacks_beside(git: &Path, executable: impl Fn(&Path, &str) -> bool) -> Option<String> {
    let folder = git.parent()?;
    restricted_tool(folder, executable).map(|tool| format!(
        "git's folder {} holds {tool}, which ACCEPT 06 keeps off the restricted PATH; \
         Windows makes the git symlink only in Developer Mode or with admin rights",
        folder.display(),
    ))
}
