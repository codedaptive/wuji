use super::{ExitCode, OutValue, Report, THE_REPEAT};

pub(crate) fn hooked_commit_refusal_report(
    verb: &str,
    refusal: &wuji_types::HookedCommitRefusal,
    nothing_moved: &str,
) -> Report {
    let hook = refusal.hook;
    let code = refusal.code;
    let mut lines = vec![format!("the {hook} hook refused the commit, exit {code}"), nothing_moved.to_string()];
    lines.extend(refusal.output.lines().map(|line| format!("output: {line}")));
    let code = u64::try_from(code).unwrap_or(0);
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(format!("whoever maintains the {hook} hook")),
        next: format!("fix what it reports, then {THE_REPEAT}"),
        fields: vec![
            ("hook".to_string(), OutValue::Text(hook.to_string())),
            ("code".to_string(), OutValue::Number(code)),
            ("output".to_string(), OutValue::Text(refusal.output.clone())),
        ],
    }
}
