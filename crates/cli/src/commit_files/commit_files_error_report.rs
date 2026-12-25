//! The report of land's commit_files_with_commit_hooks refusing or failing (a CommitFilesError), in the
//! cli's own words: land's, snapshot's, gitio's and oplog's Display texts are never printed, only the oids an error
//! carries and a signing failure's signer output (commit_signing_report), with one exception: an op log lock error is lock_report's report (busy_lock_report's when the lock is
//! busy), which prints oplog's own text for a lock error it has no words for (any other lock error).
//! commit_files_error_report_tests covers it.

use land::{CommitFilesError, LandError};
use wuji_types::OplogError;

use super::commit_paths_error_report;
use crate::landing::{land_error_report, landing_refusal};
use crate::lock::busy_lock_report;
use crate::report::{next_word, Report};

const VERB: &str = "commit-files";

/// - NotLanding: refused, no landing is in flight; next lands a squash first.
/// - NotLanded: refused, the landing state and integration disagree; next finds the op that moved integration in the
///   log and restores it, as land_error_report's IntegrationElsewhere does; the ref goes in as a fill-in word
///   (report::next_word), so the printed next shows it as one shell word and --json shows it raw.
/// - FolderOffTip: refused, the integration folder is not on integration's tip; next repeats the landing verb that
///   last moved integration.
/// - Paths: commit_paths_error_report.
/// - Land(Oplog(Lock)): busy_lock_report. The op log's lock refuses only the land-commit-files apply, which runs after
///   the commit is written and the landing state names it as pending (land's record_integration_commit), so a busy
///   lock's line ends with that in place of "; nothing ran".
/// - Every other Land: land_error_report.
///
/// Each NotLanding, NotLanded and FolderOffTip refusal is exit 3, outcome "refused", owner
/// refs/heads/<integration_branch>, no fields, its last line "nothing was written and no ref moved".
pub fn commit_files_error_report(error: &CommitFilesError, integration_branch: &str) -> Report {
    let integration_ref = format!("refs/heads/{integration_branch}");
    let (line, next) = match error {
        CommitFilesError::NotLanding => (
            format!("no landing is in flight on {integration_branch}: nothing has landed since the last publish"),
            "ccwuji land <commit> --actor <name> lands a squash; then commit-files adds to that landing".to_string(),
        ),
        CommitFilesError::NotLanded { landed, integration } => (
            format!("the landing state names {landed}, but integration is at {integration}"),
            format!(
                "find the op that moved it with ccwuji log --ref {ref_word}, then ccwuji restore <op id> {ref_word} \
                 --actor <name>",
                ref_word = next_word(&integration_ref)
            ),
        ),
        CommitFilesError::FolderOffTip { folder, integration } => {
            let folder = folder.as_ref().map_or("no commit".to_string(), ToString::to_string);
            (
                format!("the integration folder stands on {folder}, not on integration's tip {integration}"),
                "repeat the landing verb that last moved integration (ccwuji land, ccwuji back-out or ccwuji publish finish a \
                 stopped integration folder move), then ccwuji commit-files again"
                    .to_string(),
            )
        }
        CommitFilesError::Paths(error) => return commit_paths_error_report(VERB, error),
        CommitFilesError::Land(LandError::Oplog(OplogError::Lock(lock))) => {
            return busy_lock_report(
                VERB,
                lock,
                "the commit was written and the landing state names it as pending; integration did not move",
            )
        }
        CommitFilesError::Land(error) => return land_error_report(VERB, error, integration_branch),
    };
    landing_refusal(VERB, vec![line, "nothing was written and no ref moved".to_string()], &integration_ref, next)
}
