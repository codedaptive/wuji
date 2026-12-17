// codechi:test zit
//! path_why_value: the object {path, why}, in that order.

use std::path::Path;

use super::{path_why_value, OutValue};

#[test]
fn a_path_and_why_are_an_object_of_path_then_why() {
    assert_eq!(
        path_why_value(Path::new("/w/.req.wuji-set-aside.1"), "permission denied"),
        OutValue::Object(vec![
            ("path".to_string(), OutValue::Text("/w/.req.wuji-set-aside.1".to_string())),
            ("why".to_string(), OutValue::Text("permission denied".to_string())),
        ])
    );
}
