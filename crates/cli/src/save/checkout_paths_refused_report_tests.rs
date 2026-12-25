// codechi:test zut
use std::path::PathBuf;

use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::RefusedPath;

use super::checkout_paths_refused_report;

#[test]
fn a_checkouts_refused_path_names_no_request() {
    let paths = [RefusedPath { path: PathBuf::from("src/.env"), why: "matches **/.env".to_string() }];
    assert_eq!(
        checkout_paths_refused_report(&paths, None),
        Report {
            verb: "save".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "refused: src/.env (matches **/.env)".to_string(),
                "nothing was committed and the branch did not move; the work is kept in the snapshot ref".to_string(),
            ],
            owner: Some("this checkout".to_string()),
            next: "ccwuji save \"<sentence>\" --path <path> to save it as it is, or take it out of the folder"
                .to_string(),
            fields: vec![(
                "refused_paths".to_string(),
                OutValue::Raw(vec!["{\"path\":\"src/.env\",\"why\":\"matches **/.env\"}".to_string()]),
            )],
        }
    );
}
