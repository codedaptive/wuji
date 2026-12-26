use wuji_types::{GitError, Version};

use super::{failure_report, ExitCode, Report};

pub fn git_floor_report(verb: &str, command: &str, error: &GitError) -> Report {
    let killed = error.is_killed_by_signal();
    if error.code.is_some() || (!error.args.is_empty() && !killed) {
        return failure_report(verb, &error.to_string());
    }
    let floor = format!("{}.{}", Version::FLOOR.major, Version::FLOOR.minor);
    let (line, next) = if killed {
        (
            error.stderr.clone(),
            format!(
                "install a working git {floor} or newer first among PATH's absolute entries, then run ccwuji {command} again"
            ),
        )
    } else if error.is_unavailable() {
        let line = "git could not be run: Wuji runs only the first git on an absolute PATH entry, and none was there, \
                    or it did not start or did not answer in time";
        (
            match error.unavailable_reason() {
                Some(reason) => format!("{line}; the cause: {reason}"),
                None => line.to_string(),
            },
            format!(
                "put a working git {floor} or newer first among PATH's absolute entries, then run ccwuji {command} again"
            ),
        )
    } else {
        (error.stderr.clone(), format!("install git {floor} or newer, then run ccwuji {command} again"))
    };
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line],
        owner: Some("this machine's git".to_string()),
        next,
        fields: Vec::new(),
    }
}
