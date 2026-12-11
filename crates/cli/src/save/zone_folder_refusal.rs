//! zone_folder_refusal: the report of a `ccwuji snapshot` run in a zone folder, which has no snapshot ref.

use std::path::Path;

use crate::report::{ExitCode, Report};

/// Exit 3 "refused", naming the zone folder at `folder`, owned by the zone's coordinator (the zone folder is the
/// zone's, as folder_error_owner says of a ZoneFolder); nothing ran. The next names the command in the folders
/// that have a snapshot ref.
pub fn zone_folder_refusal(folder: &Path) -> Report {
    Report {
        verb: "snapshot".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!(
            "ccwuji snapshot runs in a request or attempt folder; {} is a zone folder",
            folder.display()
        )],
        owner: Some("the zone's coordinator".to_string()),
        next: "run ccwuji snapshot --actor <name> in a request or attempt folder".to_string(),
        fields: Vec::new(),
    }
}
