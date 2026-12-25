// codechi:test zut
use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::{JoinAnswer, Oid};

use super::{checkout_resolve_report, ResolveOutcome};

const FROM: &str = "1111111111111111111111111111111111111111";
const TO: &str = "2222222222222222222222222222222222222222";
const ONTO: &str = "3333333333333333333333333333333333333333";
const SNAPSHOT: &str = "4444444444444444444444444444444444444444";
const SNAPSHOT_REF: &str = "refs/wuji/checkout-snap/work-a";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn report(answer: JoinAnswer) -> Report {
    let outcome = ResolveOutcome {
        request_ref: "refs/heads/work-a".to_string(),
        finished_move: None,
        snapshot_ref: SNAPSHOT_REF.to_string(),
        snapshot_written: false,
        snapshot_commit: oid(SNAPSHOT),
        answer,
        kept_merge: None,
    };
    checkout_resolve_report(&outcome, "work-a", "main", &oid(ONTO))
}

fn fields(rest: Vec<(&str, OutValue)>) -> Vec<(String, OutValue)> {
    let mut all = vec![
        ("branch", text("work-a")),
        ("parent", text("main")),
        ("finished_move_from", OutValue::Null),
        ("finished_move_to", OutValue::Null),
    ];
    all.extend(rest);
    all.into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

#[test]
fn a_checkouts_finished_resolve_is_rebased_onto_its_parent() {
    let answer = JoinAnswer::Rebased {
        request_ref: "refs/heads/work-a".to_string(),
        from: oid(FROM),
        to: oid(TO),
        folder_tree: None,
        not_replayed: vec![],
    };
    assert_eq!(
        report(answer),
        Report {
            verb: "resolve".to_string(),
            exit: ExitCode::Done,
            outcome: "rebased".to_string(),
            lines: vec![
                "rebased: work-a moved from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222, replayed onto main at \
                 3333333333333333333333333333333333333333"
                    .to_string(),
            ],
            owner: None,
            next: "ccwuji join".to_string(),
            fields: fields(vec![
                ("from", text(FROM)),
                ("to", text(TO)),
                ("base", text(ONTO)),
                ("snapshot_ref", text(SNAPSHOT_REF)),
                ("snapshot_commit", text(SNAPSHOT)),
            ]),
        }
    );
}

#[test]
fn a_checkouts_first_resolve_lists_the_files_it_wrote() {
    let answer = JoinAnswer::FilesWritten {
        commit: oid(TO),
        files: vec!["a.txt".into()],
        skipped: vec![],
        gitlinks: vec![],
    };
    assert_eq!(
        report(answer),
        Report {
            verb: "resolve".to_string(),
            exit: ExitCode::Conflict,
            outcome: "files-written".to_string(),
            lines: vec![
                "files written: the conflicted versions of commit 2222222222222222222222222222222222222222, markers \
                 included; no ref moved"
                    .to_string(),
                "  a.txt".to_string(),
            ],
            owner: None,
            next: "fix the files, then ccwuji resolve".to_string(),
            fields: fields(vec![
                ("commit", text(TO)),
                ("files", OutValue::Texts(vec!["a.txt".to_string()])),
                ("skipped", OutValue::Texts(vec![])),
                ("gitlinks", OutValue::Texts(vec![])),
            ]),
        }
    );
}
