use std::path::PathBuf;
use std::time::Duration;

use gitio::Git;
use wuji_types::Oid;

use super::{integration_folder, integration_move_error_report, RefusedMoveNext};
use crate::config::Config;
use crate::folder::move_folder_with_config;
use crate::report::{ExitCode, Report};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub fn move_integration_folder<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    verb: &str,
    integration_branch: &str,
    old: &Oid,
    new: &Oid,
    actor: &str,
    done: &str,
    repeat: &str,
    then: RefusedMoveNext,
    folders_wait: Duration,
) -> Result<Option<PathBuf>, Report> {
    if old == new {
        return Ok(None);
    }
    let folder = integration_folder(git, integration_branch).map_err(|reason| Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "folder-not-moved".to_string(),
        lines: vec![
            done.to_string(),
            format!("{reason}, so the integration folder was not found and not moved"),
            format!("{verb} stopped here"),
        ],
        owner: Some("the repository's worktrees".to_string()),
        next: format!("check that git can list this repository's worktrees, then repeat the same command: {repeat}"),
        fields: Vec::new(),
    })?;
    let Some(path) = folder else {
        return Ok(None);
    };
    match move_folder_with_config(git, log, config, &path, old, new, None, actor, folders_wait) {
        Ok(()) => Ok(Some(path)),
        Err(error) => Err(integration_move_error_report(verb, done, &path, old, new, error, repeat, then)),
    }
}
