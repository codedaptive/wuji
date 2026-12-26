// codechi:test zut

use std::path::Path;
use verbs::report::{failure_report, git_folder_gone, ExitCode, OutValue, Report};
use verbs::zone_folder_move::{FollowedFolder, ZoneFolderOutcome};
use wuji_types::GitError;

use super::follow_answer::with_followed;

#[test]
fn with_followed_preserves_folder_gone_and_combines_other_notes() {
    let folder = Path::new("/w/cli");
    let rows = [
        (
            "folder gone",
            git_folder_gone(
                "join", &GitError::no_folder(folder), folder,
                vec!["moved branch".into(), "joined request".into()],
            ).unwrap(),
            Some(Ok(FollowedFolder::Brought(ZoneFolderOutcome::Failed {
                folder: "/w/zone".into(), why: "git unavailable".into(),
            }))),
            Report {
                verb: "join".into(), exit: ExitCode::Refused, outcome: "folder-gone".into(),
                lines: vec![
                    "moved branch".into(), "joined request".into(),
                    "zone folder /w/zone not moved: git unavailable".into(),
                    "no folder at /w/cli; nothing else changed".into(),
                ],
                owner: Some("whoever gave the folder".into()),
                next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".into(),
                fields: vec![("folder".into(), OutValue::Text("/w/cli".into()))],
            },
        ),
        (
            "failure with follow failure",
            failure_report("join", "request failed"),
            Some(Ok(FollowedFolder::Brought(ZoneFolderOutcome::Failed {
                folder: "/w/zone".into(), why: "git unavailable".into(),
            }))),
            Report {
                verb: "join".into(), exit: ExitCode::Failure, outcome: "failed".into(),
                lines: vec!["request failed".into(), "zone folder /w/zone not moved: git unavailable".into()],
                owner: Some("the zone's coordinator".into()),
                next: "clear what stopped git in each zone folder that failed; then ccwuji folder refresh /w/zone --actor <name>; and in the request folder: repeat the same command".into(),
                fields: vec![],
            },
        ),
        (
            "no followed folder",
            failure_report("join", "request failed"),
            None,
            Report {
                verb: "join".into(), exit: ExitCode::Failure, outcome: "failed".into(),
                lines: vec!["request failed".into()], owner: None,
                next: "repeat the same command".into(), fields: vec![],
            },
        ),
    ];
    for (case, report, followed, expected) in rows {
        assert_eq!(with_followed(report, "cli", followed), expected, "{case}");
    }
}
