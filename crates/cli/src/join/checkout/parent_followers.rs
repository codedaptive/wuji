use gitio::Git;
use verbs::context::branch_short_name;
use verbs::report::{failure_report, Report};
use wuji_api::{FoldersOps, GitRepo};
use wuji_types::FolderError;

use super::{parent_checked_out_report, parent_follower_lock, ParentFollower};
use crate::upkeep::folders_error_report;

const VERB: &str = "join";

pub(crate) fn parent_followers<F: FoldersOps>(
    git: &Git,
    folders: &F,
    parent_ref: &str,
) -> Result<Vec<ParentFollower>, Report> {
    let parent = branch_short_name(parent_ref);
    let attached =
        ::land::attached_checkouts(git, parent).map_err(|error| failure_report(VERB, &error.to_string()))?;
    let (mut followers, mut others) = (Vec::new(), Vec::new());
    for path in attached {
        let git_dir = git.git_dir(&path).map_err(|error| {
            folders_error_report(
                VERB,
                &FolderError::FolderUnreachable { path: path.clone(), why: error.to_string() },
            )
        })?;
        let record =
            folders.read_checkout_record(&git_dir).map_err(|error| folders_error_report(VERB, &error))?;
        if record.is_some_and(|record| record.branch == parent_ref) {
            followers.push(ParentFollower { lock: parent_follower_lock(&path, &git_dir)?, path });
        } else {
            others.push(path);
        }
    }
    if others.is_empty() {
        Ok(followers)
    } else {
        Err(parent_checked_out_report(parent, &others))
    }
}
