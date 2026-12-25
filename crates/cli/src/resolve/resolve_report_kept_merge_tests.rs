// codechi:test zut
use wuji_types::{JoinAnswer, Oid};

use super::{resolve_report, ResolveOutcome};
use verbs::report::{ExitCode, OutValue, Report};

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";
const THREE: &str = "3333333333333333333333333333333333333333";
const SNAP: &str = "4444444444444444444444444444444444444444";
const REQUEST_REF: &str = "refs/heads/req/core/fix-1";
const SNAP_REF: &str = "refs/wuji/snap/core/fix-1";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn null(name: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Null)
}

#[test]
fn a_rebase_keeping_partners_reports_the_new_merge_with_the_moved_tail() {
    let result = ResolveOutcome {
        request_ref: REQUEST_REF.to_string(),
        finished_move: None,
        snapshot_ref: SNAP_REF.to_string(),
        snapshot_written: true,
        snapshot_commit: oid(SNAP),
        answer: JoinAnswer::Rebased {
            request_ref: REQUEST_REF.to_string(),
            from: oid(ONE),
            to: oid(TWO),
            folder_tree: None,
            not_replayed: vec![],
        },
        kept_merge: Some(oid(THREE)),
    };
    assert_eq!(
        resolve_report(&result),
        Report {
            verb: "resolve".to_string(),
            exit: ExitCode::Done,
            outcome: "rebased".to_string(),
            lines: vec![
                "rebased: refs/heads/req/core/fix-1 moved from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222, replayed onto a new merge \
                 3333333333333333333333333333333333333333 of the zone with its partners; the folder moved with it; \
                 the snapshot ref moved as the work was saved first"
                    .to_string(),
                "the unit tests must run again".to_string(),
            ],
            owner: None,
            next: "ccwuji join".to_string(),
            fields: vec![
                null("finished_move_from"),
                null("finished_move_to"),
                text("request_ref", REQUEST_REF),
                text("from", ONE),
                text("to", TWO),
                text("snapshot_ref", SNAP_REF),
                text("snapshot_commit", SNAP),
            ],
        }
    );
}
