use verbs::report::{fill_next_words, next_word};
use wuji_types::{write_json_string, FolderKind, FolderRecord, ListedRecord, SkipKind, SkippedFolder};

pub fn skipped_entry(folder: &SkippedFolder) -> (String, String) {
    let path = folder.path.display().to_string();
    let (presence, why, reason, step) = match &folder.kind {
        SkipKind::Gone { .. } => {
            let force = match &folder.record {
                ListedRecord::Checkout(_) | ListedRecord::Folder(FolderRecord { kind: FolderKind::Request, .. }) => "",
                ListedRecord::Folder(FolderRecord { kind: FolderKind::Zone | FolderKind::Attempt(_), .. }) => " --force",
            };
            ("gone", None, "its folder is gone".to_string(),
                format!("ccwuji folder remove {}{force} --actor <name>", next_word(&path)))
        }
        SkipKind::Unreachable { why } => (
            "unreachable", Some(why), format!("it cannot be reached: {why}"),
            "reach the volume it was on, then repeat".to_string(),
        ),
        SkipKind::Unreadable { why } => (
            "unreadable", Some(why), format!("it cannot be read: {why}"),
            format!("make {} readable by this user, then repeat ccwuji disk --actor <name>", next_word(&path)),
        ),
    };
    let mut json = String::from(r#"{"path":"#);
    write_json_string(&mut json, &path);
    json.push_str(",\"presence\":");
    write_json_string(&mut json, presence);
    json.push_str(",\"why\":");
    match why {
        Some(text) => write_json_string(&mut json, &fill_next_words(text, str::to_string)),
        None => json.push_str("null"),
    }
    json.push_str(",\"next\":");
    write_json_string(&mut json, &fill_next_words(&step, str::to_string));
    json.push('}');
    (format!("{path} was not measured: {reason}; next: {step}"), json)
}
