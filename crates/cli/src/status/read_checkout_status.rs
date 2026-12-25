use gitio::Git;
use verbs::context::branch_short_name;
use verbs::report::{failure_report, next_word, ExitCode, Report};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{CheckoutRecord, FolderError};

use super::CheckoutStatus;
use crate::upkeep::folders_error_report;

const VERB: &str = "status";

pub(crate) fn read_checkout_status(git: &Git, record: &CheckoutRecord) -> Result<CheckoutStatus, Report> {
    let tip_of = |refname: &str| {
        git.read_ref(refname).map_err(|_| failure_report(VERB, &format!("git could not read {refname}")))
    };
    let parent_tip = tip_of(&record.parent)?.ok_or_else(|| {
        folders_error_report(VERB, &FolderError::ParentMissing { parent: record.parent.clone() })
    })?;
    let branch_tip = tip_of(&record.branch)?.ok_or_else(|| branch_missing(&record.branch))?;
    let own = git.rev_list(&record.base, &branch_tip).map_err(|_| {
        failure_report(VERB, &format!("git could not list the commits from {} to {branch_tip}", record.base))
    })?;
    Ok(CheckoutStatus {
        branch: branch_short_name(&record.branch).to_string(),
        parent: branch_short_name(&record.parent).to_string(),
        base: record.base.clone(),
        parent_tip,
        commits_above_base: own.len(),
    })
}

fn branch_missing(refname: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("{refname} does not exist")],
        owner: Some("this checkout".to_string()),
        next: format!("read what moved the branch with ccwuji log --ref {}, then repeat", next_word(refname)),
        fields: Vec::new(),
    }
}
