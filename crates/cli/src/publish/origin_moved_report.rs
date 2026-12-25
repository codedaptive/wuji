//! origin_moved_report: publish's OriginMoved answer in the cli's words, without the pushed field publish_report adds.
//! Its sibling test origin_moved_report_tests pins the whole report; publish_report_tests checks publish_report appends
//! pushed to it.

use std::path::Path;

use land::LandRefs;
use wuji_types::Oid;

use crate::integration_folder::integration_folder_line;
use crate::landing::PUBLISH_AGAIN;
use crate::report::{ExitCode, OutValue, Report};

const VERB: &str = "publish";

/// OriginMoved's report without the pushed field: push on names the remote's origin branch, push off the local one.
pub(super) fn origin_moved_report(found: &Oid, push: bool, refs: &LandRefs, folder: Option<&Path>) -> Report {
    let remote = &refs.remote;
    let origin_branch = &refs.origin_branch;
    let (moved, owner, repeat) = if push {
        (
            format!("someone else moved {remote}'s {origin_branch} to {found}; nothing was published"),
            format!("whoever pushed {found} to {remote}"),
            PUBLISH_AGAIN,
        )
    } else {
        (
            format!(
                "someone else moved the local {origin_branch} to {found}; nothing was published and nothing was \
                 fetched"
            ),
            format!("whoever moved the local {origin_branch} to {found}"),
            "ccwuji publish --no-push --actor <name>",
        )
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "origin-moved".to_string(),
        lines: vec![
            moved,
            format!("the local {origin_branch} and integration are on {found}; the squash and its ref are kept"),
            integration_folder_line(folder, found),
        ],
        owner: Some(owner),
        next: format!("land the change's squash again onto {found}: ccwuji land <commit> --actor <name>, then {repeat}"),
        fields: vec![
            ("found".to_string(), OutValue::Text(found.to_string())),
            ("integration".to_string(), OutValue::Text(found.to_string())),
            ("folder".to_string(), folder.map_or(OutValue::Null, |path| OutValue::Text(path.display().to_string()))),
        ],
    }
}
