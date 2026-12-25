//! What happens at the edge to an answer that carries savings.

use std::env::var_os;
use std::fs::read_to_string;
use std::path::Path;

use oplog_files::unix_now;

use super::{
    append_savings_log, rfc3339_utc, savings_line_on, savings_line_shown, savings_log_line, savings_session,
    tokens_saved_env, user_dir,
};
use crate::home::home_dir;
use crate::moot::find_common_dir;
use verbs::report::Report;
use crate::savings::{answer_chars, report_savings, tokens_of, without_savings};

/// A report without savings comes back untouched, and nothing is read. One with savings is always logged to
/// `<XDG_STATE_HOME or ~/.local/state>/ccwuji/savings.jsonl` (plain or json, switch on or off, session or not) with
/// the time, the repository's common git dir (find_common_dir, read from files; null outside one), `cwd`, the
/// verb, the output and baseline tokens and CODETEAM_SESSION (null when unset or empty). Then --json returns the
/// report as it is; for plain output the switch is read (savings_line_shown: CCWUJI_TOKENS_SAVED, then savings_line
/// in `<XDG_CONFIG_HOME or ~/.config>/ccwuji/config.json`, then the session) and, when it is off, the savings are
/// removed so no line is printed. `~` is home_dir: HOME, or USERPROFILE on Windows. Never fails and never prints.
pub fn record_savings(report: Report, json: bool, cwd: &Path) -> Report {
    let Some(savings) = report_savings(&report) else {
        return report;
    };
    let session = savings_session(var_os("CODETEAM_SESSION").as_deref());
    if let Some(state) = user_dir(var_os("XDG_STATE_HOME").as_deref(), home_dir().as_deref(), ".local/state") {
        let output = tokens_of(answer_chars(&report));
        let baseline = tokens_of(savings.baseline_chars);
        let line = savings_log_line(
            &rfc3339_utc(unix_now()),
            find_common_dir(cwd).as_deref(),
            cwd,
            &report.verb,
            output,
            baseline,
            session.as_deref(),
        );
        append_savings_log(&state, &line);
    }
    if json {
        return report;
    }
    let config = user_dir(var_os("XDG_CONFIG_HOME").as_deref(), home_dir().as_deref(), ".config")
        .and_then(|dir| read_to_string(dir.join("config.json")).ok());
    let env = tokens_saved_env(var_os("CCWUJI_TOKENS_SAVED").as_deref());
    match savings_line_shown(env, savings_line_on(config.as_deref()), session.is_some()) {
        true => report,
        false => without_savings(report),
    }
}
