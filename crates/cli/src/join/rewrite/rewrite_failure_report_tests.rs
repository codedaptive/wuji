// codechi:test zut

use std::path::Path;

use verbs::report::{ExitCode, OutValue, Report};
use verbs::request_base::BaseReadError;
use wuji_types::Oid;

use super::rewrite_failure_report;

#[test]
fn rewrite_failure_report_preserves_prior_effects_and_describes_failure() {
    let oid = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let rows = [
        ("gone", vec![], None, None, BaseReadError::Gone, Report {
            verb: "undo".into(), exit: ExitCode::Refused, outcome: "folder-gone".into(),
            lines: vec!["no folder at /f; nothing changed".into()],
            owner: Some("whoever gave the folder".into()),
            next: "nothing to do here: there is no folder at /f; ccwuji disk lists the folders that stand".into(),
            fields: vec![("folder".into(), OutValue::Text("/f".into()))],
        }),
        ("gone after done", vec!["moved ref".into()], Some("finished"), None, BaseReadError::Gone, Report {
            verb: "undo".into(), exit: ExitCode::Refused, outcome: "folder-gone".into(),
            lines: vec!["moved ref".into(), "finished".into(), "no folder at /f; nothing else changed".into()],
            owner: Some("whoever gave the folder".into()),
            next: "nothing to do here: there is no folder at /f; ccwuji disk lists the folders that stand".into(),
            fields: vec![("folder".into(), OutValue::Text("/f".into()))],
        }),
        ("undo earlier", vec!["moved ref".into(), "the base of /f is rewritten".into()], None, None, BaseReadError::Gone, Report {
            verb: "undo".into(), exit: ExitCode::Refused, outcome: "folder-gone".into(),
            lines: vec!["moved ref".into(), "the base of /f is rewritten".into(), "no folder at /f; nothing else changed".into()],
            owner: Some("whoever gave the folder".into()),
            next: "nothing to do here: there is no folder at /f; ccwuji disk lists the folders that stand".into(),
            fields: vec![("folder".into(), OutValue::Text("/f".into()))],
        }),
        ("failed after done", vec!["moved ref".into()], Some("finished"), Some(&oid), BaseReadError::Failed("read failed".into()), Report {
            verb: "undo".into(), exit: ExitCode::Failure, outcome: "failed".into(),
            lines: vec!["moved ref".into(), "finished; the folder record was not rewritten and the folder did not move: read failed".into()],
            owner: None, next: "repeat the same command".into(), fields: vec![],
        }),
        ("failed onto", vec!["moved ref".into()], None, Some(&oid), BaseReadError::Failed("read failed".into()), Report {
            verb: "undo".into(), exit: ExitCode::Failure, outcome: "failed".into(),
            lines: vec!["moved ref".into(), "the folder record of /f was not rewritten to base aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa and the folder did not move: read failed".into()],
            owner: None, next: "repeat the same command".into(), fields: vec![],
        }),
        ("failed without onto", vec![], None, None, BaseReadError::Failed("read failed".into()), Report {
            verb: "undo".into(), exit: ExitCode::Failure, outcome: "failed".into(),
            lines: vec!["the folder record of /f was not rewritten and the folder did not move: read failed".into()],
            owner: None, next: "repeat the same command".into(), fields: vec![],
        }),
    ];
    for (name, earlier, done, onto, error, expected) in rows {
        assert_eq!(rewrite_failure_report("undo", Path::new("/f"), &earlier, done, onto, error), expected, "{name}");
    }
}
