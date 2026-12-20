use crate::GitError;
use wuji_types::SIGNING_FAILED_STDERR;

pub(crate) fn signing_failure_error(output: &str) -> GitError {
    GitError {
        args: Vec::new(),
        code: None,
        stderr: match output {
            "" => SIGNING_FAILED_STDERR.to_string(),
            _ => format!("{SIGNING_FAILED_STDERR}: {output}"),
        },
    }
}
