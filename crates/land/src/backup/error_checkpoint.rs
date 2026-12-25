use wuji_types::{BranchPush, GitError};

pub(crate) fn error_checkpoint(error: &GitError, unreachable: bool, pre_push: bool) -> BranchPush {
    if unreachable {
        let stderr = error.stderr.as_str();
        let reason = stderr.strip_suffix('\n').map_or(stderr, |rest| rest.strip_suffix('\r').unwrap_or(rest));
        return BranchPush::Unreachable { reason: reason.to_owned() };
    }
    if pre_push {
        let mut lines = error.stderr.lines();
        lines.next_back();
        return BranchPush::LocalHookRefused { output: lines.map(str::to_owned).collect() };
    }
    BranchPush::Failed { reason: error.to_string() }
}
