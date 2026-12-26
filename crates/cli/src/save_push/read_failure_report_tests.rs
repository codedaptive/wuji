use verbs::report::{ExitCode, OutValue};
use wuji_types::{ChangeId, Oid, SaveOutcome, SavedChange, SavedPath};

use super::read_failure_report;
use crate::save::SavedLocal;

struct Row {
    name: &'static str,
    local: Option<SavedLocal>,
    commit: Option<Oid>,
    lines: Vec<&'static str>,
    save_fields: Vec<(&'static str, OutValue)>,
    saved_field: Vec<String>,
    commit_field: OutValue,
}

#[test]
fn read_failure_report_keeps_the_save_and_names_the_read() {
    let id = || Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let local = |written, change_id, saved| SavedLocal {
        saved: SaveOutcome {
            commit: id(), tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(), written,
            change_id, refused: vec![], saved,
        }, formatted: None, finished: None, moved: None,
    };
    let rows = [
        Row {
            name: "saved",
            local: Some(local(
                true, Some(ChangeId::parse("kkkkllllmmmmnnnnoooopppprrrrssss").unwrap()),
                vec![SavedPath { path: "src/a.rs".into(), change: SavedChange::Modified }],
            )),
            commit: Some(id()),
            lines: vec![
                "saved commit 1111111111111111111111111111111111111111 on the request's branch, change ID kkkkllllmmmmnnnnoooopppprrrrssss",
                "modified src/a.rs",
                "the commit is saved here; reading refs/heads/req/cli/save-push before the push failed: index locked",
            ],
            save_fields: vec![
                ("finished_move_from", OutValue::Null), ("finished_move_to", OutValue::Null),
                ("written", OutValue::Bool(true)), ("change_id", OutValue::Text("kkkkllllmmmmnnnnoooopppprrrrssss".into())),
                ("refused", OutValue::Texts(vec![])), ("cap", OutValue::Null),
            ],
            saved_field: vec!["{\"path\":\"src/a.rs\",\"change\":\"modified\"}".into()],
            commit_field: OutValue::Text("1111111111111111111111111111111111111111".into()),
        },
        Row {
            name: "unchanged",
            local: Some(local(false, None, vec![])),
            commit: Some(id()),
            lines: vec![
                "nothing changed since the last save; no save commit written (HEAD is 1111111111111111111111111111111111111111)",
                "reading refs/heads/req/cli/save-push before the push failed: index locked",
            ],
            save_fields: vec![
                ("finished_move_from", OutValue::Null), ("finished_move_to", OutValue::Null),
                ("written", OutValue::Bool(false)), ("change_id", OutValue::Null),
                ("refused", OutValue::Texts(vec![])), ("cap", OutValue::Null),
            ],
            saved_field: vec![],
            commit_field: OutValue::Text("1111111111111111111111111111111111111111".into()),
        },
        Row {
            name: "tip",
            local: None,
            commit: None,
            lines: vec!["reading refs/heads/req/cli/save-push before the push failed: index locked"],
            save_fields: vec![],
            saved_field: vec![],
            commit_field: OutValue::Null,
        },
    ];
    let mut failures = Vec::new();
    for Row { name, local, commit, lines, save_fields, saved_field, commit_field } in rows {
        let result = std::panic::catch_unwind(|| {
            let report = read_failure_report(
                local.as_ref(), None, None, commit.as_ref(), "cloud", "refs/heads/req/cli/save-push", "index locked",
            );
            assert_eq!(report.verb, "save-push", "{name}");
            assert_eq!(report.exit, ExitCode::Failure, "{name}");
            assert_eq!(report.outcome, "failed", "{name}");
            assert_eq!(report.owner, None, "{name}");
            assert_eq!(report.next, "ccwuji save-push", "{name}");
            assert_eq!(report.lines, lines, "{name}");
            let mut expected = save_fields;
            expected.extend([
                ("saved", OutValue::Raw(saved_field)), ("commit", commit_field),
                ("remote", OutValue::Text("cloud".into())), ("ref", OutValue::Text("refs/heads/req/cli/save-push".into())),
                ("remote_commit", OutValue::Null), ("unsaved", OutValue::Texts(vec![])),
                ("kept", OutValue::Null), ("reason", OutValue::Text("index locked".into())),
            ]);
            assert_eq!(report.fields, expected.into_iter().map(|(key, value)| (key.to_string(), value)).collect::<Vec<_>>(), "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
