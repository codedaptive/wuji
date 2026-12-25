// codechi:test rit
use wuji_types::{ChangeId, Oid, WithdrawAnswer};

use super::withdraw_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

const COMMIT: &str = "1111111111111111111111111111111111111111";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";
const NEW_SQUASH: &str =
    "ccwuji squash core --actor <name> makes a new squash, with a new change ID, when the zone is ready for review";
const NEW_REQUEST_SQUASH: &str = "ccwuji squash core --only task --actor <name> makes a new squash, with a new change \
                                  ID, when the request is ready for review";

fn done(outcome: &str, lines: &[&str], next: &str, withdrawn: OutValue, change_id: OutValue) -> Report {
    Report {
        verb: "withdraw".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: next.to_string(),
        fields: vec![
            ("zone".to_string(), OutValue::Text("core".to_string())),
            ("withdrawn".to_string(), withdrawn),
            ("change_id".to_string(), change_id),
        ],
    }
}

#[test]
fn each_answer_is_its_report() {
    let commit = Oid::parse(COMMIT).unwrap();
    let change_id = Some(ChangeId::parse(CHANGE).unwrap());
    let with_id = WithdrawAnswer::Withdrawn { commit: commit.clone(), change_id };
    let without_id = WithdrawAnswer::Withdrawn { commit, change_id: None };
    for (name, request, answer, mut expected) in [
        (
            "withdrawn with a change ID",
            None,
            &with_id,
            done(
                "withdrawn",
                &[
                    "withdrew zone core's squash: commit 1111111111111111111111111111111111111111 (change \
                     kkkkllllmmmmnnnnooooppppqqqqrrrr)",
                    "refs/wuji/squash/core is deleted; no other ref moved",
                ],
                NEW_SQUASH,
                OutValue::Text(COMMIT.to_string()),
                OutValue::Text(CHANGE.to_string()),
            ),
        ),
        (
            "withdrawn without a change ID",
            None,
            &without_id,
            done(
                "withdrawn",
                &[
                    "withdrew zone core's squash: commit 1111111111111111111111111111111111111111 (no change ID)",
                    "refs/wuji/squash/core is deleted; no other ref moved",
                ],
                NEW_SQUASH,
                OutValue::Text(COMMIT.to_string()),
                OutValue::Null,
            ),
        ),
        (
            "absent",
            None,
            &WithdrawAnswer::Absent,
            done(
                "nothing-to-withdraw",
                &["zone core has no squash at refs/wuji/squash/core; nothing was written"],
                "nothing to do",
                OutValue::Null,
                OutValue::Null,
            ),
        ),
        (
            "withdrawn with a change ID",
            Some("task"),
            &with_id,
            done(
                "withdrawn",
                &[
                    "withdrew core/task's squash: commit 1111111111111111111111111111111111111111 (change \
                     kkkkllllmmmmnnnnooooppppqqqqrrrr)",
                    "refs/wuji/request-squash/core/task is deleted; no other ref moved",
                ],
                NEW_REQUEST_SQUASH,
                OutValue::Text(COMMIT.to_string()),
                OutValue::Text(CHANGE.to_string()),
            ),
        ),
        (
            "withdrawn without a change ID",
            Some("task"),
            &without_id,
            done(
                "withdrawn",
                &[
                    "withdrew core/task's squash: commit 1111111111111111111111111111111111111111 (no change ID)",
                    "refs/wuji/request-squash/core/task is deleted; no other ref moved",
                ],
                NEW_REQUEST_SQUASH,
                OutValue::Text(COMMIT.to_string()),
                OutValue::Null,
            ),
        ),
        (
            "absent",
            Some("task"),
            &WithdrawAnswer::Absent,
            done(
                "nothing-to-withdraw",
                &["core/task has no squash at refs/wuji/request-squash/core/task; nothing was written"],
                "nothing to do",
                OutValue::Null,
                OutValue::Null,
            ),
        ),
    ] {
        let mut report = withdraw_report("core", request, answer);
        if request.is_some() {
            report.next = fill_next_words(&report.next, |word| shell_word_for(word, false));
            expected = with_request(expected);
        }
        assert_eq!(report, expected, "{name}, request={request:?}");
    }
}

fn with_request(report: Report) -> Report {
    let mut fields = report.fields;
    fields.push(("request".to_string(), OutValue::Text("task".to_string())));
    Report { fields, ..report }
}

#[test]
fn a_withdrawn_zone_with_a_space_is_one_shell_word_in_the_squash_next() {
    let answer = WithdrawAnswer::Withdrawn { commit: Oid::parse(COMMIT).unwrap(), change_id: None };
    let next = withdraw_report("my zone", None, &answer).next;
    assert_eq!(
        fill_next_words(&next, |word| shell_word_for(word, false)),
        "ccwuji squash 'my zone' --actor <name> makes a new squash, with a new change ID, when the zone is ready for \
         review"
    );
    let next = withdraw_report("my zone", Some("my task"), &answer).next;
    assert_eq!(
        fill_next_words(&next, |word| shell_word_for(word, false)),
        "ccwuji squash 'my zone' --only 'my task' --actor <name> makes a new squash, with a new change ID, when the \
         request is ready for review"
    );
}
