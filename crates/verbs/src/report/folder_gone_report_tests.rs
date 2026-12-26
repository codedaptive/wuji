// codechi:test zut

use std::path::Path;
use wuji_types::GitError;
use crate::context::{context_report, ContextError};
use super::{folder_gone_report, ExitCode, OutValue, Report};

#[test]
fn folder_gone_report_names_the_folder_and_prior_moves() {
    let rows = [
        ("nothing moved", vec![], vec!["no folder at /tmp/x/gone; nothing changed"]),
        ("earlier move", vec!["a ref moved".to_string()], vec!["a ref moved", "no folder at /tmp/x/gone; nothing else changed"]),
    ];
    for (case, earlier, lines) in rows {
        assert_eq!(folder_gone_report("status", Path::new("/tmp/x/gone"), earlier), Report {
            verb: "status".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
            lines: lines.into_iter().map(str::to_string).collect(),
            owner: Some("whoever gave the folder".to_string()),
            next: "nothing to do here: there is no folder at /tmp/x/gone; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/tmp/x/gone".to_string()))],
        }, "{case}");
    }
}

#[test]
fn context_report_names_a_missing_folder() {
    let error = ContextError::Git(GitError::no_folder(Path::new("/tmp/x/gone")));
    assert_eq!(context_report("save", &error), Report {
        verb: "save".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
        lines: vec!["no folder at /tmp/x/gone; nothing changed".to_string()],
        owner: Some("whoever gave the folder".to_string()),
        next: "nothing to do here: there is no folder at /tmp/x/gone; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/tmp/x/gone".to_string()))],
    });
}
