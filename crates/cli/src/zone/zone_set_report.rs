use super::ZoneSetChange;
use verbs::report::{ExitCode, OutValue, Report};

pub fn zone_set_report(change: &ZoneSetChange, written: bool) -> Report {
    let old = change.old_paths.as_deref().map(list).unwrap_or_else(|| "(not listed)".to_string());
    let mut lines = vec![format!("zone {} paths: {old} -> {}", change.zone, list(&change.new_paths))];
    let root_files = match &change.root_files {
        Some((before, after)) => {
            lines.push(format!("root files: {} -> {}", list(before), list(after)));
            values(Some(before), after)
        }
        None => OutValue::Null,
    };
    lines.push("a folder made from now on takes these; one already made keeps its paths until it is refreshed".to_string());
    Report {
        verb: "zone".to_string(),
        exit: ExitCode::Done,
        outcome: if written { "set" } else { "already-set" }.to_string(),
        lines,
        owner: None,
        next: "ccwuji folder refresh <zone folder path> --actor <name>".to_string(),
        fields: vec![
            ("zone".to_string(), OutValue::Text(change.zone.clone())),
            ("added".to_string(), OutValue::Bool(change.added)),
            ("paths".to_string(), values(change.old_paths.as_deref(), &change.new_paths)),
            ("root_files".to_string(), root_files),
        ],
    }
}

fn list(items: &[String]) -> String {
    if items.is_empty() { "(none)".to_string() } else { items.join(", ") }
}

fn values(old: Option<&[String]>, new: &[String]) -> OutValue {
    OutValue::Object(vec![
        ("old".to_string(), old.map_or(OutValue::Null, |items| OutValue::Texts(items.to_vec()))),
        ("new".to_string(), OutValue::Texts(new.to_vec())),
    ])
}
