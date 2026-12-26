use snapshot::folder_saved_state;
use verbs::context::branch_short_name;
use verbs::report::{failure_report, snapshot_step_failure, Holder, Report};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_system::System;
use wuji_types::{CheckoutRecord, JoinRunError, Oid};

use super::{checkout_join_refusal_report, CheckoutJoinFacts};
use crate::join::RequestRun;

const VERB: &str = "join";

pub(crate) fn read_checkout_join_facts(
    run: &RequestRun,
    record: &CheckoutRecord,
    base: &Oid,
) -> Result<CheckoutJoinFacts, Report> {
    let git = &run.git;
    let (branch, parent) = (branch_short_name(&record.branch), branch_short_name(&record.parent));
    let own = Some(run.folder.toplevel.as_path());
    let refused = |error: JoinRunError| checkout_join_refusal_report(VERB, &error, branch, parent, None, own);
    let fail = |error: wuji_types::GitError| failure_report(VERB, &error.to_string());
    let parent_tip = git
        .read_ref(&record.parent)
        .map_err(fail)?
        .ok_or_else(|| refused(JoinRunError::ZoneMissing(record.parent.clone())))?;
    let branch_tip = git
        .read_ref(&record.branch)
        .map_err(fail)?
        .ok_or_else(|| refused(JoinRunError::RequestMissing(record.branch.clone())))?;
    let settings = &run.settings;
    let folder_tree = folder_saved_state(git, &System, &run.target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| snapshot_step_failure(VERB, &error, None, Holder::Checkout, Some(&run.folder.toplevel)))?
        .tree;
    Ok(CheckoutJoinFacts {
        folder_tree,
        branch_tree: git.commit_info(&branch_tip).map_err(fail)?.tree,
        base_tree: git.commit_info(base).map_err(fail)?.tree,
        parent_in_branch: git.is_ancestor(&parent_tip, &branch_tip).map_err(fail)?,
        commits_since_base: !git.rev_list(base, &branch_tip).map_err(fail)?.is_empty(),
        parent_tip,
        branch_tip,
    })
}
