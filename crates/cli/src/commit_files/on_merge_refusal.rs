//! The refusal of `ccwuji commit-files` in a zone folder standing on a partner merge (ccwuji folder refresh --with).

use std::path::Path;

use wuji_types::RecordedBase;

use verbs::report::{next_word, ExitCode, OutValue, Report};

/// None when the folder's record names no merge. A `merge` is exit 3 "refused", before anything is read or written:
/// the named paths there would carry partner content onto zone/<zone>. Lines: the folder stands on the merge with its
/// partner zones, then that nothing was written and no ref moved; owner "zone <zone>"; next the plain refresh that
/// brings the folder back to its zone's tip, then commit-files again, the folder going in as a fill-in word
/// (report::next_word), so the printed next shows it as one shell word and --json shows it raw. Fields zone and merge.
pub fn on_merge_refusal(zone: &str, folder: &Path, merge: Option<&RecordedBase>) -> Option<Report> {
    let merge = merge?;
    let folder = folder.display();
    let partners: Vec<&str> = merge.partners.iter().map(|partner| partner.zone.as_str()).collect();
    Some(Report {
        verb: "commit-files".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!(
                "the zone folder {folder} stands on the partner merge {} with zones {}: a commit there would carry \
                 partner content onto zone/{zone}",
                merge.base,
                partners.join(", ")
            ),
            "nothing was written and no ref moved".to_string(),
        ],
        owner: Some(format!("zone {zone}")),
        next: format!(
            "ccwuji folder refresh {} --actor <name>, then ccwuji commit-files again",
            next_word(&folder.to_string())
        ),
        fields: vec![
            ("zone".to_string(), OutValue::Text(zone.to_string())),
            ("merge".to_string(), OutValue::Text(merge.base.to_string())),
        ],
    })
}
