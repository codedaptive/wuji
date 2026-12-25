use std::path::Path;

use wuji_types::FolderError;

use verbs::report::{failure_report, Report};
use crate::upkeep::folders_error_report;

pub fn disk_error_report(error: &FolderError, cwd: &Path) -> Report {
    let FolderError::Git(git) = error else {
        return folders_error_report("disk", error);
    };
    let (folder, args) = match git.args.as_slice() {
        [flag, path, rest @ ..] if flag == "-C" => (Path::new(path), rest),
        args => (cwd, args),
    };
    let mut line = String::from("ccwuji disk: a git run failed");
    if !args.is_empty() {
        line.push_str(": git ");
        line.push_str(&args.join(" "));
    }
    line.push_str(&format!(" in {}", folder.display()));
    if let Some(reason) = git.stderr.lines().map(str::trim).find(|s| !s.is_empty()) {
        line.push_str(": ");
        line.push_str(reason);
    }
    failure_report("disk", &line)
}
