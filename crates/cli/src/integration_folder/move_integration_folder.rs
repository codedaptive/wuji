//! Moves the integration folder, the worktree on the integration branch, after a verb moved that branch, or when
//! finish_stopped_move finishes a move a stopped run left undone.
//! No sibling test: it runs git and the op log. The integration tests crates/cli/tests/land_runs/run_back_out_tests.rs
//! and crates/cli/tests/land_runs/run_publish_tests.rs cover it through the binary; folder_move_refusal_report_tests
//! covers the refusal's text. The integration tests crates/cli/tests/land_runs/land_flow/stopped.rs cover:
//! - files with local changes in the way in the integration folder when land, back-out or publish (OriginMoved)
//!   moves the integration branch: exit 3 "folder-not-moved" listing the paths, the folder unchanged; move them
//!   out (or put them back to the index copy), then for back-out and publish repeat the same command, and for land
//!   back out the batch and land again each squash that stands (a plain repeat of land still finishes the move
//!   while the batch has not grown);
//! - land's refused move, then another zone's squash appended to the batch: clear, ccwuji back-out and ccwuji land for
//!   both squashes end with the folder clean at the batch's tip;
//! - the same files in the way at a finish of a stopped move: exit 3 "folder-not-moved" listing the paths,
//!   integration not moved by that run, the folder unchanged; move them out (or put them back to the index copy),
//!   repeat: the move finishes and the verb goes on.
//!
//! Both finish only when the folder was cleared as the next says: a clear that resets the index to HEAD leaves no
//! stall for the repeat to see, and the files are then their owner's, unreported.

use std::path::PathBuf;
use std::time::Duration;

use gitio::{Git, Oid};

use super::{integration_folder, integration_move_error_report, RefusedMoveNext};
use crate::config::Config;
use crate::folder::move_folder_with_config;
use crate::report::{ExitCode, Report};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub fn move_integration_folder(
    git: &Git,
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
    match move_folder_with_config(git, config, &path, old, new, None, actor, folders_wait) {
        Ok(()) => Ok(Some(path)),
        Err(error) => Err(integration_move_error_report(verb, done, &path, old, new, error, repeat, then)),
    }
}
