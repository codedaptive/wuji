// codechi:test zit
//! zone_folder_refusal: a snapshot in a zone folder is refused (exit 3) naming the folder it was given, owned by the
//! zone's coordinator, with a next that names ccwuji snapshot with --actor in a request or attempt folder.

use std::path::Path;

use super::zone_folder_refusal;
use verbs::report::{ExitCode, Report};

#[test]
fn a_zone_folder_is_refused_naming_it() {
    for (folder, line) in [
        ("/w/zone-core", "ccwuji snapshot runs in a request or attempt folder; /w/zone-core is a zone folder"),
        (
            "/repo/folders/land",
            "ccwuji snapshot runs in a request or attempt folder; /repo/folders/land is a zone folder",
        ),
    ] {
        assert_eq!(
            zone_folder_refusal(Path::new(folder)),
            Report {
                verb: "snapshot".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![line.to_string()],
                owner: Some("the zone's coordinator".to_string()),
                next: "run ccwuji snapshot --actor <name> in a request or attempt folder".to_string(),
                fields: Vec::new(),
            },
            "{folder}"
        );
    }
}
