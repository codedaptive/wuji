// codechi:test zit
//! request_unsaved: exit 3 refused, owned by this request, naming the request folder whose work is not saved;
//! nothing ran.

use std::path::Path;

use super::request_unsaved;
use verbs::report::{ExitCode, Report};

#[test]
fn request_unsaved_names_the_folder_and_this_request() {
    for (folder, line) in [
        ("/w/fix-1", "the request folder /w/fix-1 holds work that is not saved"),
        ("/w/my fix", "the request folder /w/my fix holds work that is not saved"),
    ] {
        assert_eq!(
            request_unsaved(Path::new(folder)),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![line.to_string(), "nothing ran".to_string()],
                owner: Some("this request".to_string()),
                next: "repeat once the request folder's work is saved".to_string(),
                fields: Vec::new(),
            },
            "{folder}"
        );
    }
}
