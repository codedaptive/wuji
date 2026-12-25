use verbs::args::LockNeed;
use verbs::lock::lock_name_for;
use verbs::report::{failure_report, ExitCode, Report};
use wuji_types::{zone_is_valid, LockName};

pub fn push_lock(branch: &str) -> Result<LockName, Report> {
    if zone_is_valid(branch) {
        return lock_name_for(LockNeed::Branch, branch)
            .ok_or_else(|| failure_report("push", "push needs a branch lock"));
    }
    Err(Report {
        verb: "push".into(),
        exit: ExitCode::Refused,
        outcome: "refused".into(),
        lines: vec![format!("the branch name {branch:?} cannot name a lock file; nothing ran")],
        owner: None,
        next: "push a branch named with letters, digits, '-', '_' and '.', not starting with '.'".into(),
        fields: Vec::new(),
    })
}
