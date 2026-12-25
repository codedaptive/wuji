//! integration_tip_answer: integration_tip's decision on what git's read of the integration branch returned.

use wuji_types::{GitError, Oid};

use super::TipRead;
use crate::landing::ref_missing_refusal;
use crate::report::{failure_report, Report};

/// The tip when the branch exists. A missing branch read BeforeWrite is ref_missing_refusal of
/// refs/heads/<integration> (exit 3); one read AfterWrite, or a read git failed either way, is `verb`'s failure_report
/// "git could not read the integration branch <integration>" (exit 5).
pub fn integration_tip_answer(
    read: Result<Option<Oid>, GitError>,
    verb: &str,
    integration: &str,
    when: TipRead,
) -> Result<Oid, Report> {
    match (read, when) {
        (Ok(Some(tip)), _) => Ok(tip),
        (Ok(None), TipRead::BeforeWrite) => Err(ref_missing_refusal(verb, &format!("refs/heads/{integration}"))),
        _ => Err(failure_report(verb, &format!("git could not read the integration branch {integration}"))),
    }
}
