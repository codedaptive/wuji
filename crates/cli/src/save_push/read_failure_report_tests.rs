use verbs::report::{ExitCode, OutValue};
use wuji_types::{ChangeId, Oid, SaveOutcome, SavedChange, SavedPath};

use super::read_failure_report;
use crate::save::SavedLocal;

#[test]
fn read_failure_report_keeps_the_save_and_names_the_read() {
    let id = || Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let local = SavedLocal {
        saved: SaveOutcome {
            commit: id(), tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(), written: true,
            change_id: Some(ChangeId::parse("kkkkllllmmmmnnnnoooopppprrrrssss").unwrap()), refused: vec![],
            saved: vec![SavedPath { path: "src/a.rs".into(), change: SavedChange::Modified }],
        }, formatted: None, finished: None, moved: None,
    };
    let failed = "the commit is saved here; reading refs/heads/req/cli/save-push before the push failed: index locked";
    for (name, with_sentence) in [("saved", true), ("tip", false)] {
        let commit = id();
        let report = read_failure_report(
            with_sentence.then_some(&local), None, with_sentence.then_some(&commit), "cloud",
            "refs/heads/req/cli/save-push", "index locked",
        );
        assert_eq!(report.verb, "save-push", "{name}");
        assert_eq!(report.exit, ExitCode::Failure, "{name}");
        assert_eq!(report.outcome, "failed", "{name}");
        assert_eq!(report.owner, None, "{name}");
        assert_eq!(report.next, "ccwuji save-push", "{name}");
        let expected_lines = if with_sentence { vec![
            "saved commit 1111111111111111111111111111111111111111 on the request's branch, change ID kkkkllllmmmmnnnnoooopppprrrrssss",
            "modified src/a.rs", failed,
        ] } else { vec![failed] };
        assert_eq!(report.lines, expected_lines, "{name}");
        let mut expected = if with_sentence { vec![
            ("finished_move_from", OutValue::Null), ("finished_move_to", OutValue::Null),
            ("written", OutValue::Bool(true)), ("change_id", OutValue::Text("kkkkllllmmmmnnnnoooopppprrrrssss".into())),
            ("refused", OutValue::Texts(vec![])), ("cap", OutValue::Null),
        ] } else { vec![] };
        expected.extend([
            ("saved", OutValue::Raw(if with_sentence { vec!["{\"path\":\"src/a.rs\",\"change\":\"modified\"}".into()] } else { vec![] })),
            ("commit", if with_sentence { OutValue::Text("1111111111111111111111111111111111111111".into()) } else { OutValue::Null }),
            ("remote", OutValue::Text("cloud".into())), ("ref", OutValue::Text("refs/heads/req/cli/save-push".into())),
            ("remote_commit", OutValue::Null), ("unsaved", OutValue::Texts(vec![])),
            ("kept", OutValue::Null), ("reason", OutValue::Text("index locked".into())),
        ]);
        assert_eq!(report.fields, expected.into_iter().map(|(key, value)| (key.to_string(), value)).collect::<Vec<_>>(), "{name}");
    }
}
