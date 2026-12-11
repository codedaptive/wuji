//! request_unsaved: `ccwuji folder keep <k>`'s refusal when the request folder holds work that is not saved.

use std::path::Path;

use crate::report::{ExitCode, Report};

/// Exit 3 "refused", owned by this request: the request folder at `toplevel` holds work that is not saved (or a file
/// the cap refused); nothing ran.
pub(crate) fn request_unsaved(toplevel: &Path) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("the request folder {} holds work that is not saved", toplevel.display()),
            "nothing ran".to_string(),
        ],
        owner: Some("this request".to_string()),
        next: "repeat once the request folder's work is saved".to_string(),
        fields: Vec::new(),
    }
}
