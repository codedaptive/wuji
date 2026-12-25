// codechi:test rit
//! origin_moved_report: push on and push off, each with and without a moved integration folder; the whole Report, with
//! fields found, integration and folder and no pushed field.

use std::path::Path;

use land::LandRefs;
use wuji_types::Oid;

use super::origin_moved_report;
use crate::report::{ExitCode, OutValue, Report};

const FOUND: &str = "3333333333333333333333333333333333333333";
const PUSH_ON_FIRST: &str =
    "someone else moved origin's main to 3333333333333333333333333333333333333333; nothing was published";
const PUSH_OFF_FIRST: &str = "someone else moved the local main to 3333333333333333333333333333333333333333; nothing \
                              was published and nothing was fetched";
const PUSH_ON_OWNER: &str = "whoever pushed 3333333333333333333333333333333333333333 to origin";
const PUSH_OFF_OWNER: &str = "whoever moved the local main to 3333333333333333333333333333333333333333";
const PUSH_ON_NEXT: &str = "land the change's squash again onto 3333333333333333333333333333333333333333: ccwuji land \
                            <commit> --actor <name>, then ccwuji publish --actor <name>";
const PUSH_OFF_NEXT: &str = "land the change's squash again onto 3333333333333333333333333333333333333333: ccwuji \
                             land <commit> --actor <name>, then ccwuji publish --no-push --actor <name>";
const FOLDER_MOVED: &str = "moved the integration folder /work/integration to 3333333333333333333333333333333333333333";
const NO_FOLDER: &str = "no integration folder to move";

#[test]
fn origin_moved_report_names_who_moved_which_origin_and_the_folder() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let folder = Some(Path::new("/work/integration"));
    let folder_text = OutValue::Text("/work/integration".to_string());
    let rows = [
        (true, folder, PUSH_ON_FIRST, FOLDER_MOVED, PUSH_ON_OWNER, PUSH_ON_NEXT, folder_text.clone()),
        (true, None, PUSH_ON_FIRST, NO_FOLDER, PUSH_ON_OWNER, PUSH_ON_NEXT, OutValue::Null),
        (false, folder, PUSH_OFF_FIRST, FOLDER_MOVED, PUSH_OFF_OWNER, PUSH_OFF_NEXT, folder_text),
        (false, None, PUSH_OFF_FIRST, NO_FOLDER, PUSH_OFF_OWNER, PUSH_OFF_NEXT, OutValue::Null),
    ];
    for (push, folder, first, folder_line, owner, next, folder_field) in rows {
        assert_eq!(
            origin_moved_report(&Oid::parse(FOUND).unwrap(), push, &refs, folder),
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Refused,
                outcome: "origin-moved".to_string(),
                lines: vec![
                    first.to_string(),
                    "the local main and integration are on 3333333333333333333333333333333333333333; the squash and \
                     its ref are kept"
                        .to_string(),
                    folder_line.to_string(),
                ],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: vec![
                    ("found".to_string(), OutValue::Text(FOUND.to_string())),
                    ("integration".to_string(), OutValue::Text(FOUND.to_string())),
                    ("folder".to_string(), folder_field),
                ],
            },
            "push {push}, folder {folder:?}"
        );
    }
}
