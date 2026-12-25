// codechi:test zut
use std::path::PathBuf;

use verbs::report::{ExitCode, OutValue};
use wuji_types::{BaseJoinAnswer, JoinAnswer, Oid, RequestBase};

use super::checkout_answer_part;
use crate::join::AnswerPart;

const FROM: &str = "1111111111111111111111111111111111111111";
const TO: &str = "2222222222222222222222222222222222222222";
const ONTO: &str = "3333333333333333333333333333333333333333";
const PARENT_REF: &str = "refs/heads/main";
const MOVED: &str = "refs/heads/work-a moved as the work was saved first";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn done(line: &str, fields: Vec<(String, OutValue)>, outcome: &'static str, next: &'static str) -> AnswerPart {
    AnswerPart { lines: vec![line.to_string()], fields, exit: ExitCode::Done, outcome, next }
}

#[test]
fn each_checkout_answer_names_the_branch_and_its_parent() {
    let joined = || BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref: PARENT_REF.into(), request_tip: oid(TO) });
    let on_parent = "nothing to do: the checkout is on its parent";
    let conflicted = |first: &str| AnswerPart {
        lines: vec![
            first.to_string(),
            "  src/a.rs".to_string(),
            "ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again"
                .to_string(),
        ],
        fields: vec![
            text("commit", TO),
            ("files".to_string(), OutValue::Texts(vec!["src/a.rs".to_string()])),
            text("state", "/r/wuji-join.json"),
        ],
        exit: ExitCode::Conflict,
        outcome: "conflicted",
        next: "ccwuji resolve",
    };
    let rows = [
        (
            "the parent moved forward",
            BaseJoinAnswer::Plain(JoinAnswer::FastForwarded {
                zone_ref: PARENT_REF.into(),
                from: oid(FROM),
                to: oid(TO),
            }),
            Some(MOVED),
            done(
                "joined: main moved forward from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222",
                vec![text("from", FROM), text("to", TO)],
                "joined",
                on_parent,
            ),
        ),
        (
            "a repeat",
            joined(),
            None,
            done(
                "joined: main already holds work-a at 2222222222222222222222222222222222222222; nothing moved",
                vec![text("tip", TO)],
                "joined",
                on_parent,
            ),
        ),
        (
            "a repeat after a save",
            joined(),
            Some(MOVED),
            done(
                "joined: main already holds work-a at 2222222222222222222222222222222222222222; refs/heads/work-a \
                 moved as the work was saved first; nothing else moved",
                vec![text("tip", TO)],
                "joined",
                on_parent,
            ),
        ),
        (
            "rebased",
            BaseJoinAnswer::Rebased {
                request_ref: "refs/heads/work-a".into(),
                from: oid(FROM),
                to: oid(TO),
                base: RequestBase { base: oid(ONTO), partners: vec![] },
            },
            None,
            done(
                "rebased: work-a moved from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222, replayed onto main at \
                 3333333333333333333333333333333333333333",
                vec![text("from", FROM), text("to", TO), text("base", ONTO)],
                "rebased",
                "ccwuji join",
            ),
        ),
        (
            "conflicted",
            BaseJoinAnswer::Plain(JoinAnswer::Conflicted {
                commit: oid(TO),
                files: vec![PathBuf::from("src/a.rs")],
                state: PathBuf::from("/r/wuji-join.json"),
                not_replayed: vec![],
            }),
            None,
            conflicted(
                "conflicted: commit 2222222222222222222222222222222222222222 did not apply; no ref moved and the \
                 folder stays at the checkout's tip",
            ),
        ),
    ];
    for (name, answer, moved, expected) in rows {
        assert_eq!(checkout_answer_part(&answer, "work-a", "main", moved), Some(expected), "{name}");
    }
}

#[test]
fn an_answer_only_a_partners_join_gives_is_no_checkout_answer() {
    let answer = BaseJoinAnswer::PartnersConflicted { zone: "core".into(), files: vec![] };
    assert_eq!(checkout_answer_part(&answer, "work-a", "main", None), None);
}
