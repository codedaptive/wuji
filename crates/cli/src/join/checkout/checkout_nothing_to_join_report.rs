use verbs::report::{with_moved_first, ExitCode, OutValue, Report};
use wuji_types::Oid;

pub(crate) fn checkout_nothing_to_join_report(branch: &str, parent: &str, base: &Oid, moved: Option<&str>) -> Report {
    let lines = vec![
        format!("{branch} changes nothing beyond {parent} at {}", base.short_id()),
        "nothing was joined; its commits and snapshots are kept".to_string(),
    ];
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "nothing-to-join".to_string(),
        lines: with_moved_first(moved, lines),
        owner: Some(branch.to_string()),
        next: "check that the folder's own work is saved (ccwuji status), then ccwuji join".to_string(),
        fields: vec![("base".to_string(), OutValue::Text(base.to_string()))],
    }
}
