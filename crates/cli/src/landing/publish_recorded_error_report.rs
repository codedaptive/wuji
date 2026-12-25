//! publish_recorded_error_report: the report of a `ccwuji publish` or `ccwuji publish-hotfix` (through
//! as_publish_hotfix) that land refused or did not record, in the cli's own words (SPEC-cli 06, the publish row;
//! SPEC-land 04 "A push not recorded").

use wuji_types::{LandRefs, PublishRecordedError};

use super::{publish_error_report, PUBLISH_AGAIN};
use verbs::report::{failure_report, Report};

const VERB: &str = "publish";

/// Publish is publish_error_report's report. PushNotRecorded is a failure (exit 5, no owner, no fields): the push ran,
/// `(pushed)` when the remote took the new commit and `(refused)` when not, but the op log did not record it; the
/// intent stays open, so the next step is a plain publish, which settles it from the remote.
pub fn publish_recorded_error_report(error: &PublishRecordedError, refs: &LandRefs) -> Report {
    match error {
        PublishRecordedError::Publish(error) => publish_error_report(error, refs),
        PublishRecordedError::PushNotRecorded { pushed, .. } => Report {
            next: PUBLISH_AGAIN.to_string(),
            ..failure_report(
                VERB,
                &format!(
                    "the push ran ({}) but the op log did not record it",
                    if *pushed { "pushed" } else { "refused" }
                ),
            )
        },
    }
}
