use super::Checkpoint;
use wuji_types::GitError;

pub(crate) fn error_checkpoint(error: &GitError, unreachable: bool, pre_push: bool) -> Checkpoint {
    if unreachable {
        let stderr = error.stderr.as_str();
        let reason = stderr.strip_suffix('\n').map_or(stderr, |rest| rest.strip_suffix('\r').unwrap_or(rest));
        return Checkpoint::Unreachable { reason: reason.to_owned() };
    }
    if pre_push {
        let mut lines = error.stderr.lines();
        lines.next_back();
        return Checkpoint::LocalHookRefused { output: lines.map(str::to_owned).collect() };
    }
    Checkpoint::Failed { reason: error.to_string() }
}
