//! with_resolution: a landed `ccwuji land --resolution` report with the resolution the landing state records for
//! its squash.

use wuji_types::Oid;

use crate::report::{OutValue, Report};

/// `report` with the field `resolution` pushed: the commit's text, and the line `landed on the resolution
/// <resolution>` placed right after the landed line (lines[1]); Null and no line when `resolution` is None (the
/// squash landed without one). Nothing else changes.
pub fn with_resolution(mut report: Report, resolution: Option<&Oid>) -> Report {
    let value = match resolution {
        Some(resolution) => {
            report.lines.insert(1.min(report.lines.len()), format!("landed on the resolution {resolution}"));
            OutValue::Text(resolution.to_string())
        }
        None => OutValue::Null,
    };
    report.fields.push(("resolution".to_string(), value));
    report
}
