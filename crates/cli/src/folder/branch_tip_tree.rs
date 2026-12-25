use gitio::Git;
use wuji_api::GitObjects;
use wuji_types::{FolderKind, Oid, SnapshotTarget};

use verbs::report::{failure_report, ExitCode, Report};
use crate::status::{branchless_request_line, progress_branch, ref_tip};

pub fn branch_tip_tree(git: &Git, target: &SnapshotTarget, verb: &str) -> Result<Oid, Report> {
    let refname = match target {
        SnapshotTarget::Checkout { branch, .. } => branch.clone(),
        SnapshotTarget::Request { zone, request, attempt, .. } => {
            let kind = attempt.map_or(FolderKind::Request, FolderKind::Attempt);
            let branch = progress_branch(zone, request, kind)
                .map_err(|_| failure_report(verb, &branchless_request_line(request, zone)))?;
            format!("refs/heads/{branch}")
        }
    };
    let tip = ref_tip(git, &refname, false, verb).map_err(|report| match target {
        SnapshotTarget::Checkout { .. } if report.exit == ExitCode::Refused => Report {
            owner: Some("this checkout".to_string()),
            next: "ccwuji folder remove <path> --force --actor <name>".to_string(),
            ..report
        },
        _ => report,
    })?;
    git.commit_info(&tip)
        .map(|info| info.tree)
        .map_err(|_| failure_report(verb, &format!("git could not read the commit at {refname}")))
}
