use super::{outcome_exit, outcome_word, ReleaseOutcome};
use verbs::report::Report;

pub(crate) fn release_refusal_report(verb: &str, outcome: ReleaseOutcome, lines: Vec<String>, next: String) -> Report {
    Report {
        verb: verb.to_string(),
        exit: outcome_exit(outcome),
        outcome: outcome_word(outcome).to_string(),
        lines,
        owner: None,
        next,
        fields: Vec::new(),
    }
}
