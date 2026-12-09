//! The report of a verb stopped by the git floor check: `Git::version` failed before the verb ran.
//!
//! The check runs for every verb but the exempt ones, so no exempt verb gets this report: help and `--version` never
//! reach run; install and uninstall set up the harness (checks_git_floor says why no git version stops them);
//! guard-hook runs on every ref update, where an extra `git version` process would cost every update.
//!
//! An error with an exit code is a failure report. A git killed by a signal, told by its stderr's signal tail for its
//! args, is a refusal with its own next step; any other error with args is a failure report. One with neither is a
//! refusal: gitio's Unavailable (the error `GitError::is_unavailable` answers true for), a git below the floor, or
//! `git version` output gitio cannot read. Unavailable means git could not be run: no `git` on an absolute PATH entry
//! (so none with PATH unset or empty), one that did not start, or one that did not answer in time. The error cannot
//! tell those apart, so each gets SPEC-cli 01's could-not-be-run refusal, naming all three.

use gitio::{GitError, Version};

use crate::report::{failure_report, ExitCode, Report};

/// Four answers. A git killed by a signal (no exit code, stderr ending `git <args> was stopped by signal <n>`) is
/// Refused (exit 3), outcome "refused", with its stderr as the one line; next, install a working git at gitio's floor
/// (`Version::FLOOR`, as major.minor) or newer first among PATH's absolute entries, then run `ccwuji <command>` again.
/// Any other error with args or an exit code is a failure report of the error. gitio's Unavailable
/// (`error.is_unavailable()`) is Refused, saying git could not be run because Wuji runs only the first git on an
/// absolute PATH entry and none was there, or it did not start or did not answer in time; next, put a working git at
/// the floor or newer first among PATH's absolute entries, then run `ccwuji <command>` again. Any other error (a git
/// below the floor, or `git version` output gitio cannot read) is Refused with gitio's stderr as the one line; next,
/// install git at the floor or newer, then run `ccwuji <command>` again. `verb` is the report's verb; `command` is the
/// command run, with its sub-verb for evidence, folder and guard (floor_command), since `ccwuji guard` alone is not a
/// step anyone can run.
pub(crate) fn git_floor_report(verb: &str, command: &str, error: &GitError) -> Report {
    let killed = error.code.is_none() && killed_by_signal(error);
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
        (
            "git could not be run: Wuji runs only the first git on an absolute PATH entry, and none was there, or it \
             did not start or did not answer in time"
                .to_string(),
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

/// True when stderr ends with ccvcslib's signal tail for these args, `git <args> was stopped by signal <n>`, either
/// as the whole stderr or after "<message>; ".
fn killed_by_signal(error: &GitError) -> bool {
    let Some((head, signal)) = error.stderr.rsplit_once(" was stopped by signal ") else {
        return false;
    };
    let run = format!("git {}", error.args.join(" "));
    !error.args.is_empty()
        && !signal.is_empty()
        && signal.bytes().all(|byte| byte.is_ascii_digit())
        && (head == run || head.ends_with(&format!("; {run}")))
}
