use std::path::PathBuf;

use super::landing_refusal;
use verbs::report::{next_word, OutValue, Report};

pub(crate) fn checked_out_report(verb: &str, branch: &str, paths: &[PathBuf]) -> Report {
    let shown: Vec<String> = paths.iter().map(|path| path.display().to_string()).collect();
    let mut lines: Vec<String> = shown
        .iter()
        .map(|path| {
            format!(
                "{branch} is checked out at {path}, so moving it would leave that checkout's files behind the branch"
            )
        })
        .collect();
    lines.push("nothing was pushed or moved".to_string());
    let switches: Vec<String> =
        shown.iter().map(|path| format!("git -C {} switch --detach", next_word(path))).collect();
    let scope = if shown.len() > 1 { "in each checkout named: " } else { "" };
    let mut report = landing_refusal(
        verb,
        lines,
        &format!("whoever works in {}", shown.join(" and ")),
        format!("{scope}{}, then repeat the same command", switches.join(", ")),
    );
    report.outcome = "checked-out".to_string();
    report.fields = vec![
        ("branch".to_string(), OutValue::Text(branch.to_string())),
        ("checked_out".to_string(), OutValue::Texts(shown)),
    ];
    report
}
