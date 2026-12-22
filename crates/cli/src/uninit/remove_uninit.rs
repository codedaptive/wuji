use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;

use gitio::{Git, UpdateRefsOutcome};
use oplog::KillPidProbe;

use super::{failed, folders_refused_report, guard_line, worktree_config_set, wuji_ref_deletes, UninitRemoval};
use crate::report::{ExitCode, Report};

pub fn remove_uninit(
    git: &Git,
    common: &Path,
    actor: &str,
    remote: &str,
    folders_wait: Duration,
) -> Result<UninitRemoval, Report> {
    let guard = land::guard_uninstall(git).map_err(failed)?;
    let store = Git::new(common);
    let (removed, aside) = folders::remove_every_folder(&store, actor, &KillPidProbe, folders_wait).map_err(|error| {
        folders_refused_report(&error, guard.removed.len(), &folders::sweep_set_aside(common).left)
    })?;
    let mut set_aside_left = folders::finish_set_aside(&aside);
    set_aside_left.extend(folders::sweep_set_aside(common).left);
    set_aside_left.sort_by(|a, b| a.path.cmp(&b.path));
    set_aside_left.dedup_by(|a, b| a.path == b.path);
    let deletes = wuji_ref_deletes(&store.list_refs("refs/").map_err(failed)?);
    if let UpdateRefsOutcome::Stale { refname } = store.update_refs(&deletes).map_err(failed)? {
        return Err(Report {
            verb: "uninit".into(),
            exit: ExitCode::Busy,
            outcome: "busy".into(),
            lines: vec![format!("{refname} changed before it could be removed")],
            owner: None,
            next: "ccwuji uninit again".into(),
            fields: Vec::new(),
        });
    }
    let mut branches = Vec::new();
    let mut refs = Vec::new();
    for update in deletes {
        match update.refname.strip_prefix("refs/heads/") {
            Some(branch) => branches.push(branch.to_string()),
            None => refs.push(update.refname),
        }
    }
    let worktree_config = match fs::read_to_string(common.join("config")) {
        Ok(text) => worktree_config_set(&text),
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        Err(error) => return Err(failed(error)),
    };
    clear_state(&common.join("wuji")).map_err(failed)?;
    Ok(UninitRemoval {
        guard_line: guard_line(&guard, common),
        hooks: guard.removed,
        folders: removed.into_iter().map(|(path, _)| path).collect(),
        branches,
        refs,
        set_aside_left,
        worktree_config,
        remote: remote.into(),
    })
}

fn clear_state(state: &Path) -> io::Result<()> {
    for entry in fs::read_dir(state)? {
        let entry = entry?;
        if entry.file_name() == "locks" || entry.file_name() == "config.json" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    fs::remove_file(state.join("config.json"))
}
