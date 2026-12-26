use verbs::report::{ExitCode, Holder, Report};

pub fn missing_branch_report(verb: &str, refname: &str, zone: bool, holder: Holder) -> Report {
    let (owner, next) = if zone {
        ("the zone's coordinator", format!("have the zone made, then ccwuji {verb}"))
    } else {
        let next = match holder {
            Holder::Request => format!("make the request folder again, then ccwuji {verb}"),
            Holder::Checkout => format!("{}, then ccwuji {verb}", holder.not_a_folder_next()),
        };
        (holder.owner(), next)
    };
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("the branch {refname} does not exist")],
        owner: Some(owner.to_string()),
        next,
        fields: Vec::new(),
    }
}
