use wuji_types::{DiskReport, FolderDisk, ListedRecord};

use super::{holds_json, holds_line, skipped_entry, FolderHolds};
use verbs::folder::folder_kind_text;
use verbs::report::{ExitCode, OutValue, Report};

pub fn disk_report(report: &DiskReport, holds: &[FolderHolds]) -> Report {
    let mut lines: Vec<String> = report
        .folders
        .iter()
        .zip(holds)
        .flat_map(|(folder, held)| folder_lines(folder, held))
        .collect();
    let mut skipped = Vec::new();
    for folder in &report.skipped {
        let (line, json) = skipped_entry(folder);
        lines.push(line);
        skipped.push(json);
    }
    let refs: Vec<String> = report.refs.iter().map(|(namespace, count)| format!("{namespace} {count}")).collect();
    lines.push(format!("object store: {} bytes, counted once", report.store_bytes));
    lines.push(format!("refs by namespace: {}", refs.join(", ")));
    lines.push(format!("a ccwuji sweep with no --idle-days frees up to {} bytes", report.sweep.bytes));
    let sweep = "ccwuji sweep --idle-days <n> --actor <name>";
    let steps = "the step on each skipped folder's line";
    let next = match (skipped.is_empty(), report.folders.iter().any(|folder| folder.build_bytes > 0)) {
        (true, false) => "nothing to do".to_string(),
        (true, true) => sweep.to_string(),
        (false, false) => steps.to_string(),
        (false, true) => format!("{steps}, then {sweep}"),
    };
    Report {
        verb: "disk".to_string(),
        exit: ExitCode::Done,
        outcome: "measured".to_string(),
        lines,
        owner: None,
        next,
        fields: vec![
            (
                "folders".to_string(),
                OutValue::Texts(report.folders.iter().map(|folder| folder.path.display().to_string()).collect()),
            ),
            ("store_bytes".to_string(), OutValue::Number(report.store_bytes)),
            ("refs".to_string(), OutValue::Texts(refs)),
            ("sweep_bytes".to_string(), OutValue::Number(report.sweep.bytes)),
            ("skipped".to_string(), OutValue::Raw(skipped)),
            (
                "holds".to_string(),
                OutValue::Raw(
                    report.folders.iter().zip(holds).map(|(folder, held)| holds_json(&folder.path, held)).collect(),
                ),
            ),
        ],
    }
}

fn folder_lines(folder: &FolderDisk, held: &FolderHolds) -> [String; 2] {
    let path = folder.path.display();
    let bytes = format!("files {} bytes, build {} bytes", folder.files_bytes, folder.build_bytes);
    match &folder.record {
        ListedRecord::Folder(record) => [
            format!("{path}: {}; {bytes}", folder_kind_text(record)),
            holds_line(&folder.path, record, held),
        ],
        ListedRecord::Checkout(checkout) => [
            format!("{path} is a checkout of {} on {}", short(&checkout.parent), short(&checkout.branch)),
            format!(
                "{path}: {bytes}; unsaved {} tracked, {} untracked",
                held.unsaved.tracked, held.unsaved.untracked
            ),
        ],
    }
}

fn short(refname: &str) -> &str {
    refname.strip_prefix("refs/heads/").unwrap_or(refname)
}
