use std::path::Path;

use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::CheckoutRecord;

use crate::status::NO_WORK_NEXT;

pub(crate) fn checkout_made_report(path: &Path, parent: &str, branch: &str, record: &CheckoutRecord) -> Report {
    let (path, base) = (path.display().to_string(), record.base.as_str());
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "made".to_string(),
        lines: vec![
            format!("made checkout {path} on {branch}, from {parent} at {base}"),
            format!("paths {}", record.paths.join(", ")),
        ],
        owner: None,
        next: NO_WORK_NEXT.to_string(),
        fields: vec![
            ("path".to_string(), OutValue::Text(path)),
            ("branch".to_string(), OutValue::Text(branch.to_string())),
            ("parent".to_string(), OutValue::Text(parent.to_string())),
            ("base".to_string(), OutValue::Text(base.to_string())),
            ("paths".to_string(), OutValue::Texts(record.paths.clone())),
        ],
    }
}
