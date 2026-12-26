use super::{
    help_entry_json, landing_help_lines, operator_help_lines, program_help_lines, verb_help_lines, verb_rows,
    HelpRequest, HelpTopic, HELP_GROUPS,
};
use verbs::args::{usage_report, UsageError};
use verbs::report::{ExitCode, OutValue, Report};

pub fn help_report(request: &HelpRequest) -> Report {
    let reason = match &request.topic {
        HelpTopic::Program => {
            let verbs = HELP_GROUPS
                .iter()
                .flat_map(|group| group.entries.iter().map(move |entry| help_entry_json(group, entry)))
                .collect();
            return answer(program_help_lines(), "ccwuji status", ("verbs", OutValue::Raw(verbs)));
        }
        HelpTopic::Operator => {
            return answer(operator_help_lines(), "ccwuji init", ("topic", OutValue::Text("operator".to_string())))
        }
        HelpTopic::Landing => {
            return answer(landing_help_lines(), "ccwuji init", ("topic", OutValue::Text("landing".to_string())))
        }
        HelpTopic::Verb(entry) => {
            let verbs = verb_rows(entry.name).map(|(group, row)| help_entry_json(group, row)).collect();
            return answer(verb_help_lines(entry), "ccwuji status", ("verbs", OutValue::Raw(verbs)));
        }
        HelpTopic::Unknown(word) => format!("unknown verb {word:?}"),
        HelpTopic::TooMany => "help takes at most one verb".to_string(),
    };
    usage_report(&UsageError { verb: Some("help".to_string()), reason, json: request.json })
}

fn answer(lines: Vec<String>, next: &str, (key, value): (&str, OutValue)) -> Report {
    Report {
        verb: "help".to_string(),
        exit: ExitCode::Done,
        outcome: "help".to_string(),
        lines,
        owner: None,
        next: next.to_string(),
        fields: vec![(key.to_string(), value)],
    }
}
