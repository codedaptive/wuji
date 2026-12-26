// codechi:test zut

use std::path::Path;

use super::{base_read_report, BaseReadError};
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn base_read_report_preserves_earlier_lines_and_distinguishes_gone() {
    let rows = [
        ("gone", vec![], BaseReadError::Gone, Report {
            verb: "join".into(), exit: ExitCode::Refused, outcome: "folder-gone".into(),
            lines: vec!["no folder at /f; nothing changed".into()],
            owner: Some("whoever gave the folder".into()),
            next: "nothing to do here: there is no folder at /f; ccwuji disk lists the folders that stand".into(),
            fields: vec![("folder".into(), OutValue::Text("/f".into()))],
        }),
        ("gone after move", vec!["moved ref".into()], BaseReadError::Gone, Report {
            verb: "join".into(), exit: ExitCode::Refused, outcome: "folder-gone".into(),
            lines: vec!["moved ref".into(), "no folder at /f; nothing else changed".into()],
            owner: Some("whoever gave the folder".into()),
            next: "nothing to do here: there is no folder at /f; ccwuji disk lists the folders that stand".into(),
            fields: vec![("folder".into(), OutValue::Text("/f".into()))],
        }),
        ("failed", vec![], BaseReadError::Failed("read failed".into()), Report {
            verb: "join".into(), exit: ExitCode::Failure, outcome: "failed".into(),
            lines: vec!["read failed".into()], owner: None,
            next: "repeat the same command".into(), fields: vec![],
        }),
        ("failed after move", vec!["moved ref".into()], BaseReadError::Failed("read failed".into()), Report {
            verb: "join".into(), exit: ExitCode::Failure, outcome: "failed".into(),
            lines: vec!["moved ref".into(), "read failed".into()], owner: None,
            next: "repeat the same command".into(), fields: vec![],
        }),
    ];
    for (name, earlier, error, expected) in rows {
        assert_eq!(base_read_report("join", Path::new("/f"), earlier, error), expected, "{name}");
    }
}
