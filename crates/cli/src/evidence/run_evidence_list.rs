//! run_evidence_list: `ccwuji evidence list <commit or change ID>`, a commit's evidence and what the config's rule
//! still needs for it (land evidence_for and missing_evidence; SPEC-cli 06, SPEC-land 10). Read only: no lock, no op.
//! No sibling test: it runs git and land; evidence_list_report_tests and unknown_target_report_tests cover its
//! decisions.
//! crates/cli/tests/land_runs/land_flow/evidence_list.rs covers it through the binary: the missing names by stage before
//! and after a record, by commit and by change ID; no rule (the no-rule line, JSON missing null); both lists empty
//! (the no-evidence-required line, missing []).
//! Integration tests to write (crates/cli/tests): a garbage record listed as unreadable and missing; the op log and
//! the land lock untouched.

use std::path::Path;

use gitio::Git;
use land::{missing_evidence, EvidenceGap, EvidenceRule, EvidenceStage};
use wuji_types::{GitError, Oid};

use super::{evidence_list_report, resolve_evidence_target, EvidenceTarget};
use crate::config::Config;
use crate::report::{failure_report, Report};

const VERB: &str = "evidence";

/// The commit resolved (resolve_evidence_target; its refusal is the answer); land's evidence_for of it, for the
/// records; when the config sets a rule, land's missing_evidence for that commit at EvidenceStage::Land and then at
/// EvidenceStage::Publish (no gaps without a rule); then evidence_list_report of the records, the rule and both
/// answers. A git failure of any of those reads is failure_report, exit 5.
pub fn run_evidence_list(config: &Config, cwd: &Path, target: &EvidenceTarget) -> Report {
    let git = Git::new(cwd);
    let commit = match resolve_evidence_target(&git, target) {
        Ok(commit) => commit,
        Err(report) => return report,
    };
    let rule = config.evidence.as_ref();
    let read = land::evidence_for(&git, &commit).and_then(|entries| Ok((entries, stage_gaps(&git, rule, &commit)?)));
    match read {
        Ok((entries, (land_gaps, publish_gaps))) => {
            evidence_list_report(&commit, &entries, rule, &land_gaps, &publish_gaps)
        }
        Err(error) => failure_report(VERB, &format!("git could not read the evidence of {commit}: {error}")),
    }
}

/// missing_evidence's answers for `commit` at Land, then at Publish; both empty when there is no rule.
fn stage_gaps(
    git: &Git,
    rule: Option<&EvidenceRule>,
    commit: &Oid,
) -> Result<(Vec<EvidenceGap>, Vec<EvidenceGap>), GitError> {
    let Some(rule) = rule else {
        return Ok((Vec::new(), Vec::new()));
    };
    let commits = std::slice::from_ref(commit);
    Ok((
        missing_evidence(git, rule, EvidenceStage::Land, commits)?,
        missing_evidence(git, rule, EvidenceStage::Publish, commits)?,
    ))
}
