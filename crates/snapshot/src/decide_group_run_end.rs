use wuji_types::ChildExit;
use crate::formatter_stderr_cap::FORMATTER_STDERR_CAP;
use crate::group_run_end::GroupRunEnd;
use std::io;

pub(crate) fn decide_group_run_end(exit: io::Result<ChildExit>) -> GroupRunEnd {
    match exit {
        Ok(ChildExit::Exited { code, stderr }) => GroupRunEnd::Exited { code, stderr: capped_text(&stderr) },
        Ok(ChildExit::TimedOut { limit, stderr }) => GroupRunEnd::TimedOut { limit, stderr: capped_text(&stderr) },
        Err(e) => GroupRunEnd::SpawnFailed { error: e.to_string() },
    }
}

fn capped_text(stderr: &[u8]) -> String {
    String::from_utf8_lossy(&stderr[..stderr.len().min(FORMATTER_STDERR_CAP)]).into_owned()
}
