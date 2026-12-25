use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::Oid;

use verbs::report::{failure_report, ExitCode, Report};

pub(super) fn resolve_start(git: &Git, rev: &str) -> Result<Oid, Report> {
    git.rev_parse(rev).map_err(|error| failure_report("folder", &error.to_string()))?.ok_or_else(|| Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("--start {rev} names no commit in this repository"), "nothing was made".to_string()],
        owner: None,
        next: "repeat with a --start that names a commit".to_string(),
        fields: Vec::new(),
    })
}
