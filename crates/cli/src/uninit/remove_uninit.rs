use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;

use gitio::Git;
use wuji_api::{GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{LockName, UpdateRefsOutcome};

use super::{
    failed, folders_refused_report, guard_line, remove_wuji_toml, uninit_locks_held_report,
    uninit_set_aside_failure_report, worktree_config_set, wuji_ref_deletes, UninitRemoval,
};
use crate::lock::folder_wait;
use verbs::report::{ExitCode, Report};
use crate::with_op_log;

pub fn remove_uninit(
    git: &Git,
    common: &Path,
    actor: &str,
    remote: Option<&str>,
    folders_wait: Duration,
    held: &[LockName],
) -> Result<UninitRemoval, Report> {
    let guard = land::guard_uninstall(git, &System).map_err(failed)?;
    let store = Git::new(common);
    with_op_log(&store, common, |log| {
        let (removed, aside) = folders::remove_every_folder(&store, log, &System, actor, folder_wait(folders_wait))
            .map_err(|error| {
                folders_refused_report(
                    &error,
                    guard.removed.len(),
                    folders::sweep_set_aside(&store, log, &System).ok().map(|s| s.left).as_deref(),
                )
            })?;
        let mut set_aside_left = folders::finish_set_aside(&System, &aside);
        let swept = folders::sweep_set_aside(&store, log, &System)
            .map_err(|error| {
                uninit_set_aside_failure_report(
                    &error,
                    guard.removed.len(),
                    removed.len(),
                    &set_aside_left,
                    guard_line(&guard, common),
                )
            })?;
        set_aside_left.extend(swept.left);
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
        let removal = UninitRemoval {
            guard_line: guard_line(&guard, common),
            hooks: guard.removed,
            folders: removed.into_iter().map(|(path, _)| path).collect(),
            branches,
            refs,
            set_aside_left,
            worktree_config,
            remote: remote.map(str::to_string),
        };
        log.clear_dead_locks(held)
            .map_err(|error| uninit_locks_held_report(&removal, &error))?;
        remove_wuji_toml(common, Some(&removal))?;
        clear_state(&common.join("wuji")).map_err(failed)?;
        Ok(removal)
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
