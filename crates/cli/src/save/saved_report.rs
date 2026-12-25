use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::{FormatterResult, FormatterRun, SaveOutcome};

use super::{cap_refused_line, saved_part};

pub(crate) fn saved_report(
    outcome: &SaveOutcome,
    formatted: Option<&FormatterRun>,
    finished: (Vec<String>, Vec<(String, OutValue)>),
    moved: Option<&str>,
    written_line: String,
    next: &str,
) -> Report {
    let (word, first) = if outcome.written {
        ("saved", written_line)
    } else {
        (
            "unchanged",
            format!("nothing changed since the last save; no save commit written (HEAD is {})", outcome.commit),
        )
    };
    let (mut lines, mut fields) = finished;
    lines.extend(moved.map(str::to_string));
    lines.push(first);
    let (saved_lines, saved) = saved_part(&outcome.saved);
    lines.extend(saved_lines);
    lines.extend(outcome.refused.iter().map(cap_refused_line));
    lines.extend(formatted.map(formatter_lines).unwrap_or_default());
    fields.extend([
        ("commit".to_string(), OutValue::Text(outcome.commit.to_string())),
        ("written".to_string(), OutValue::Bool(outcome.written)),
        (
            "change_id".to_string(),
            outcome.change_id.as_ref().map_or(OutValue::Null, |id| OutValue::Text(id.to_string())),
        ),
        (
            "refused".to_string(),
            OutValue::Texts(outcome.refused.iter().map(|file| file.path.display().to_string()).collect()),
        ),
        ("cap".to_string(), outcome.refused.first().map_or(OutValue::Null, |file| OutValue::Number(file.cap))),
        ("saved".to_string(), saved),
    ]);
    Report {
        verb: "save".to_string(),
        exit: ExitCode::Done,
        outcome: word.to_string(),
        lines,
        owner: None,
        next: next.to_string(),
        fields,
    }
}

fn formatter_lines(run: &FormatterRun) -> Vec<String> {
    let program = run.program.display();
    let kept = "the files were saved as they are";
    match &run.result {
        FormatterResult::Formatted => Vec::new(),
        FormatterResult::Failed { code, stderr } => {
            let ended = code.map_or("killed by a signal".to_string(), |code| format!("exit {code}"));
            let mut lines = vec![format!("the formatter {program} failed ({ended}); {kept}")];
            if !stderr.trim().is_empty() {
                lines.push(format!("formatter stderr: {}", stderr.trim()));
            }
            lines
        }
        FormatterResult::SpawnFailed { error } => {
            vec![format!("the formatter {program} could not run: {error}; {kept}")]
        }
        FormatterResult::TimedOut { limit, .. } => vec![format!(
            "the formatter {program} ran past its timeout of {} s and was stopped; {kept}",
            limit.as_secs()
        )],
    }
}
