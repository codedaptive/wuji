use wuji_types::Oid;
use wuji_types::ChangeId;
use wuji_types::{SaveOutcome, SavedChange, SavedPath};
use super::{save_push_report, PushRun};
use crate::push_answer::PushAnswer;
use verbs::report::{ExitCode, OutValue};
use crate::save::SavedLocal;

#[test]
fn save_push_report_composes_save_unsaved_and_push_in_order() {
    let id = || Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let local = |change_id: Option<&str>| SavedLocal {
        saved: SaveOutcome {
            commit: id(), tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(), written: true,
            change_id: change_id.map(|id| ChangeId::parse(id).unwrap()), refused: vec![],
            saved: vec![SavedPath { path: "src/a.rs".into(), change: SavedChange::Modified }],
        }, formatted: None, finished: None, moved: None,
    };
    let request = "refs/heads/req/cli/save-push";
    let change = "kkkkllllmmmmnnnnoooopppprrrrssss";
    let rows = [
        ("saved", None, request, Some(change), Some(
            "saved commit 1111111111111111111111111111111111111111 on the request's branch, change ID kkkkllllmmmmnnnnoooopppprrrrssss",
        ), None),
        ("checkout saved", Some("work-a"), "refs/heads/work-a", None, Some(
            "saved commit 1111111111111111111111111111111111111111 on work-a",
        ), None),
        ("tip", None, request, None, None, Some("ccwuji save-push")),
    ];
    for (name, checkout, refname, change_id, saved_line, next) in rows {
        let answer = PushAnswer {
            exit: if next.is_some() { ExitCode::Failure } else { ExitCode::Done },
            outcome: if next.is_some() { "remote-unreachable" } else { "pushed" }.into(),
            lines: vec!["push result".into()], owner: None, next: next.map(str::to_string),
            remote_commit: if next.is_some() { None } else { Some(id()) }, kept: None, reason: None,
        };
        let run = PushRun {
            local: saved_line.map(|_| local(change_id)), finished: None, checkout: checkout.map(str::to_string),
            remote: "cloud".into(), refname: refname.into(), tip: id(), unsaved: vec!["a.txt".into(), "b.txt".into()],
        };
        let report = save_push_report(&answer, &run, "ccwuji join");
        assert_eq!(report.verb, "save-push", "{name}");
        assert_eq!(report.exit, answer.exit, "{name}");
        assert_eq!(report.outcome, answer.outcome, "{name}");
        assert_eq!(report.next, next.unwrap_or("ccwuji join"), "{name}");
        let expected_lines = if let Some(saved_line) = saved_line { vec![
            saved_line, "modified src/a.rs", "not saved, so not pushed: a.txt, b.txt", "push result",
        ] } else { vec!["not saved, so not pushed: a.txt, b.txt", "push result"] };
        assert_eq!(report.lines, expected_lines, "{name}");
        let mut expected = if saved_line.is_some() { vec![
            ("finished_move_from", OutValue::Null), ("finished_move_to", OutValue::Null),
            ("written", OutValue::Bool(true)), ("change_id", change_id.map_or(OutValue::Null, |id| OutValue::Text(id.into()))),
            ("refused", OutValue::Texts(vec![])), ("cap", OutValue::Null),
        ] } else { vec![] };
        expected.extend([
            ("saved", OutValue::Raw(if saved_line.is_some() { vec!["{\"path\":\"src/a.rs\",\"change\":\"modified\"}".into()] } else { vec![] })),
            ("commit", OutValue::Text("1111111111111111111111111111111111111111".into())),
            ("remote", OutValue::Text("cloud".into())), ("ref", OutValue::Text(refname.into())),
            ("remote_commit", if saved_line.is_some() { OutValue::Text("1111111111111111111111111111111111111111".into()) } else { OutValue::Null }),
            ("unsaved", OutValue::Texts(vec!["a.txt".into(), "b.txt".into()])),
            ("kept", OutValue::Null), ("reason", OutValue::Null),
        ]);
        assert_eq!(report.fields, expected.into_iter().map(|(key, value)| (key.to_string(), value)).collect::<Vec<_>>(), "{name}");
    }
}
