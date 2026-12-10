//! PUBLISH_AGAIN: the plain publish a refused or unrecorded publish names as its next step, shared by
//! publish_error_report, publish_recorded_error_report, evidence_refusal_report, publish_report, run_publish and
//! publish-hotfix's as_publish_hotfix.

/// Publish's plain repeat; publish-hotfix's as_publish_hotfix rewrites it to publish-hotfix's own.
pub(crate) const PUBLISH_AGAIN: &str = "ccwuji publish --actor <name>";
