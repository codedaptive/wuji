use crate::report::OutValue;

pub fn dropped_object(branch: Option<&str>, snapshot: Option<&str>) -> (String, OutValue) {
    let kept = branch.or(snapshot).unwrap_or_default();
    let root = kept.rsplit_once('/').map_or(kept, |(root, _)| root);
    let text = |name: Option<&str>| name.map_or(OutValue::Null, |name| OutValue::Text(name.to_string()));
    (
        root.to_string(),
        OutValue::Object(vec![
            ("ref".to_string(), OutValue::Text(root.to_string())),
            ("branch".to_string(), text(branch)),
            ("snapshot".to_string(), text(snapshot)),
        ]),
    )
}
