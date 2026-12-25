use verbs::report::{ExitCode, Report};

pub(crate) fn checkout_joined_refusal(parent: &str, op_id: &str) -> Report {
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("op {op_id} is a completed join: {parent} holds it now"),
            "nothing was changed".to_string(),
        ],
        owner: Some(format!("whoever owns {parent}")),
        next: format!("ask whoever owns {parent} to back out op {op_id}"),
        fields: Vec::new(),
    }
}
