//! The JSON object of a path and why it was left, for the set_aside_left fields of `ccwuji folder` remove, keep and
//! drop (folder::with_set_aside_left) and the unreachable, held and set_aside_left fields of `ccwuji sweep`
//! (sweep::sweep_report).

use std::path::Path;

use super::OutValue;

/// The object {path, why}: `path` displayed as text, then `why`.
pub fn path_why_value(path: &Path, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.display().to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}
