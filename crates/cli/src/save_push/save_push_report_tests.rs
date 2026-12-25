use wuji_types::Oid;
use wuji_types::ChangeId;
use wuji_types::{SaveOutcome, SavedChange, SavedPath};
use super::{save_push_report, PushAnswer, PushRun};
use verbs::report::{ExitCode, OutValue};
use crate::save::SavedLocal;

#[test]
fn save_push_report_composes_save_unsaved_and_push_in_order() {
    let id = || Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let local = || SavedLocal {
        saved: SaveOutcome {
            commit: id(), tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(), written: true,
            change_id: Some(ChangeId::parse("kkkkllllmmmmnnnnoooopppprrrrssss").unwrap()), refused: vec![],
            saved: vec![SavedPath { path: "src/a.rs".into(), change: SavedChange::Modified }],
        }, formatted: None, finished: None, moved: None,
    };
    for (name, with_sentence, next) in [("saved", true, None), ("tip", false, Some("ccwuji save-push"))] {
        let answer = PushAnswer {
            exit: if next.is_some() { ExitCode::Failure } else { ExitCode::Done },
            outcome: if next.is_some() { "remote-unreachable" } else { "pushed" }.into(),
            lines: vec!["push result".into()], owner: None, next: next.map(str::to_string),
            remote_commit: if next.is_some() { None } else { Some(id()) }, kept: None, reason: None,
        };
        let run = PushRun {
            local: if with_sentence { Some(local()) } else { None }, finished: None, remote: "cloud".into(),
            refname: "refs/heads/req/cli/save-push".into(), tip: id(), unsaved: vec!["a.txt".into(), "b.txt".into()],
        };
        let report = save_push_report(&answer, &run, "ccwuji join");
        assert_eq!(report.verb, "save-push", "{name}");
        assert_eq!(report.exit, answer.exit, "{name}");
        assert_eq!(report.outcome, answer.outcome, "{name}");
        assert_eq!(report.next, next.unwrap_or("ccwuji join"), "{name}");
        let expected_lines = if with_sentence { vec![
            "saved commit 1111111111111111111111111111111111111111 on the request's branch, change ID kkkkllllmmmmnnnnoooopppprrrrssss",
            "modified src/a.rs", "not saved, so not pushed: a.txt, b.txt", "push result",
        ] } else { vec!["not saved, so not pushed: a.txt, b.txt", "push result"] };
        assert_eq!(report.lines, expected_lines, "{name}");
        let mut expected = if with_sentence { vec![
            ("finished_move_from", OutValue::Null), ("finished_move_to", OutValue::Null),
            ("written", OutValue::Bool(true)), ("change_id", OutValue::Text("kkkkllllmmmmnnnnoooopppprrrrssss".into())),
            ("refused", OutValue::Texts(vec![])), ("cap", OutValue::Null),
        ] } else { vec![] };
        expected.extend([
            ("saved", OutValue::Raw(if with_sentence { vec!["{\"path\":\"src/a.rs\",\"change\":\"modified\"}".into()] } else { vec![] })),
            ("commit", OutValue::Text("1111111111111111111111111111111111111111".into())),
            ("remote", OutValue::Text("cloud".into())), ("ref", OutValue::Text("refs/heads/req/cli/save-push".into())),
            ("remote_commit", if with_sentence { OutValue::Text("1111111111111111111111111111111111111111".into()) } else { OutValue::Null }),
            ("unsaved", OutValue::Texts(vec!["a.txt".into(), "b.txt".into()])),
            ("kept", OutValue::Null), ("reason", OutValue::Null),
        ]);
        assert_eq!(report.fields, expected.into_iter().map(|(key, value)| (key.to_string(), value)).collect::<Vec<_>>(), "{name}");
    }
}
