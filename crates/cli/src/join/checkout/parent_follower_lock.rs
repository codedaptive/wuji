use std::path::Path;

use verbs::report::{ExitCode, Report};
use wuji_types::{folder_id_is_valid, LockName};

pub(crate) fn parent_follower_lock(path: &Path, git_dir: &Path) -> Result<LockName, Report> {
    let id = git_dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    if folder_id_is_valid(&id) {
        return Ok(LockName::Folder(id));
    }
    let shown = path.display();
    Err(Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!(
            "checkout {shown} cannot be locked: its worktree name {id:?} cannot name a lock file; nothing was joined"
        )],
        owner: Some(format!("whoever works in {shown}")),
        next: "make that checkout again in a folder with a short plain ASCII name, then repeat the same command"
            .to_string(),
        fields: Vec::new(),
    })
}
