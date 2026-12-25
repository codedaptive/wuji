use super::{with_moved_first, ExitCode, OutValue, Report, THE_REPEAT};

pub fn commit_signing_report(verb: &str, error: &wuji_types::GitError, moved: Option<&str>) -> Option<Report> {
    let output = error.signing_failed()?.output;
    let mut lines =
        vec!["the commit could not be signed: commit.gpgSign is on in this repository's git config".to_string()];
    lines.extend(output.lines().map(|line| format!("output: {line}")));
    Some(Report {
        verb: verb.to_string(),
        exit: ExitCode::Failure,
        outcome: "signing-failed".to_string(),
        lines: with_moved_first(moved, lines),
        owner: Some("whoever holds the signing key".to_string()),
        next: format!(
            "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
             {THE_REPEAT}"
        ),
        fields: vec![("output".to_string(), OutValue::Text(output))],
    })
}
