//! The refusal of `ccwuji folder refresh` on a folder that is not a zone folder: a request folder is brought up to its
//! zone by `ccwuji join` run there; an attempt folder's attempts are settled first, as join's own refusal there says.

use std::path::Path;

use wuji_types::{FolderKind, FolderRecord};

use verbs::folder::folder_kind_text;
use crate::join::attempt_next;
use verbs::report::{next_word, ExitCode, Report};

/// None for a Zone record. A Request or Attempt record is exit 3 "refused": a line naming `path` and what the folder
/// is (folder_kind_text) and that ccwuji folder refresh runs on a zone folder, then "nothing changed"; owner "the
/// harness that makes Wuji folders". next (SPEC-cli 05): for a request folder "cd <path>, then ccwuji join", the path a
/// next_word (join takes no folder, and a step that runs in another folder is reached by cd, SPEC-cli 01); for
/// an attempt folder attempt_next("join"), the next join's own refusal there gives, since join is refused in it.
pub fn refresh_folder_refusal(path: &Path, record: &FolderRecord) -> Option<Report> {
    if record.kind == FolderKind::Zone {
        return None;
    }
    let next = match record.kind {
        FolderKind::Attempt(_) => attempt_next("join"),
        _ => format!("cd {}, then ccwuji join", next_word(&path.display().to_string())),
    };
    let path = path.display();
    Some(Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("{path} is {}: ccwuji folder refresh runs on a zone folder", folder_kind_text(record)),
            "nothing changed".to_string(),
        ],
        owner: Some("the harness that makes Wuji folders".to_string()),
        next,
        fields: Vec::new(),
    })
}
