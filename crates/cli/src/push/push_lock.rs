use verbs::args::LockNeed;
use verbs::lock::lock_name_for;
use verbs::report::{failure_report, Report};
use wuji_types::LockName;

pub fn push_lock(branch: &str) -> Result<LockName, Report> {
    lock_name_for(LockNeed::Branch, branch).ok_or_else(|| failure_report("push", "push needs a branch lock"))
}
