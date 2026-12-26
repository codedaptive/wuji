// codechi:test zut

use std::path::Path;
use wuji_types::GitError;
use super::{own_git_failure, ExitCode, OutValue, Report};

#[test]
fn own_git_failure_names_only_its_own_missing_folder() {
    let rows = [
        ("own", GitError::no_folder(Path::new("/w/cli")), Some(Path::new("/w/cli")), true),
        ("other", GitError::no_folder(Path::new("/w/other")), Some(Path::new("/w/cli")), false),
        ("no own", GitError::no_folder(Path::new("/w/cli")), None, false),
        ("ordinary", GitError::refusal(vec![], "git failed"), Some(Path::new("/w/cli")), false),
    ];
    for (case, error, own, gone) in rows {
        let expected = if gone {
            Report {
                verb: "save".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
                lines: vec!["no folder at /w/cli; nothing changed".to_string()],
                owner: Some("whoever gave the folder".to_string()),
                next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
                fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
            }
        } else {
            Report {
                verb: "save".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
                lines: vec!["git failed while saving".to_string()], owner: None,
                next: "repeat the same command".to_string(), fields: vec![],
            }
        };
        assert_eq!(own_git_failure("save", &error, own, "git failed while saving"), expected, "{case}");
    }
}
