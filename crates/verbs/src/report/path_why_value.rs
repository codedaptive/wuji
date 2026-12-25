use std::path::Path;

use super::OutValue;

pub fn path_why_value(path: &Path, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.display().to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}
