use super::kept_on::KEPT_ON;
use wuji_types::ContentOn;

pub(crate) fn kept_on_values(on: Option<ContentOn>) -> Vec<(String, String)> {
    let value = match on {
        Some(ContentOn::Zone) => "zone",
        Some(ContentOn::Origin) => "origin",
        Some(ContentOn::Parent) => "parent",
        None => return Vec::new(),
    };
    vec![(KEPT_ON.to_string(), value.to_string())]
}
