//! folder_kind_refusal: `ccwuji folder release`, `widen` and `narrow` given a folder of a kind they do not take
//! (SPEC-cli 05: release takes a request folder; widen and narrow a request or zone folder).

use std::path::Path;

use wuji_types::{FolderKind, FolderRecord};

use verbs::folder::folder_kind_text;
use verbs::report::{ExitCode, Report};

/// None when `sub` takes the folder: release a request folder, any other sub a request or zone folder. Otherwise
/// exit 3 "refused": a line naming `path`, what the folder is (folder_kind_text) and what `sub` takes, then "nothing
/// changed"; owner "the harness that makes Wuji folders"; next, for an attempt folder, keep or drop its attempts and
/// run `sub` on the request's own folder, and for a zone folder, run release on a request folder.
pub fn folder_kind_refusal(sub: &str, path: &Path, record: &FolderRecord) -> Option<Report> {
    let takes = match (sub, record.kind) {
        (_, FolderKind::Request) => return None,
        (_, FolderKind::Zone) if sub != "release" => return None,
        ("release", _) => "a request folder",
        _ => "a request or zone folder",
    };
    let path = path.display();
    let next = match record.kind {
        FolderKind::Attempt(_) => format!(
            "ccwuji folder keep <k> --actor <name> or ccwuji folder drop --actor <name> in the request's folder, then \
             ccwuji folder {sub} <request folder path> --actor <name>"
        ),
        _ => format!("ccwuji folder {sub} <request folder path> --actor <name>"),
    };
    Some(Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("{path} is {}: ccwuji folder {sub} takes {takes}", folder_kind_text(record)),
            "nothing changed".to_string(),
        ],
        owner: Some("the harness that makes Wuji folders".to_string()),
        next,
        fields: Vec::new(),
    })
}
