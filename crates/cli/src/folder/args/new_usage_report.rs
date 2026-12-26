use verbs::args::{split_usage_forms, FOLDER_SPEC};
use verbs::report::{ExitCode, Report};

pub(crate) fn new_usage_report(reason: String) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Usage,
        outcome: "usage".to_string(),
        lines: vec![reason],
        owner: None,
        next: split_usage_forms(FOLDER_SPEC.usage)
            .into_iter()
            .find(|form| form.starts_with("ccwuji folder new "))
            .unwrap_or_default(),
        fields: Vec::new(),
    }
}
