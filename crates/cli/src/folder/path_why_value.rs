//! The JSON object of a path and why it was left, for the cli's set_aside_left and unreachable fields.

use std::path::Path;

use crate::report::OutValue;

/// The object {path, why}: `path` displayed as text, then `why`.
pub fn path_why_value(path: &Path, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.display().to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}
