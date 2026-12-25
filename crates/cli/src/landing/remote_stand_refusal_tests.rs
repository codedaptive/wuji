// codechi:test rit
//! remote_stand_refusal: behind (at a commit, and absent) and diverged, each with its exit, outcome, lines, owner,
//! next and fields, under the verb given.

use land::LandRefs;
use wuji_types::Oid;

use super::remote_stand_refusal;
use crate::report::{ExitCode, OutValue, Report};

const FOUND: &str = "1111111111111111111111111111111111111111";
const EXPECTED: &str = "2222222222222222222222222222222222222222";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

#[test]
fn remote_stand_refusal_reports_a_behind_or_diverged_remote() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "upstream".to_string(),
    };
    let found = oid(FOUND);
    let expected = oid(EXPECTED);
    let rows = [
        (
            "behind",
            "publish",
            Some(&found),
            false,
            "remote-behind",
            "upstream's main at 1111111111111111111111111111111111111111 is behind the local main at \
             2222222222222222222222222222222222222222, which holds commits never pushed",
            OutValue::Text(FOUND.to_string()),
        ),
        (
            "behind, absent",
            "publish-hotfix",
            None,
            false,
            "remote-behind",
            "upstream has no main; the local main at 2222222222222222222222222222222222222222 holds commits never \
             pushed",
            OutValue::Null,
        ),
        (
            "diverged",
            "publish-hotfix",
            Some(&found),
            true,
            "remote-diverged",
            "upstream's main at 1111111111111111111111111111111111111111 and the local main at \
             2222222222222222222222222222222222222222 have each moved apart",
            OutValue::Text(FOUND.to_string()),
        ),
    ];
    for (name, verb, found, diverged, outcome, first, found_field) in rows {
        assert_eq!(
            remote_stand_refusal(verb, &refs, found, &expected, diverged, "the still line", "the next step"),
            Report {
                verb: verb.to_string(),
                exit: ExitCode::Refused,
                outcome: outcome.to_string(),
                lines: vec![first.to_string(), "the still line".to_string()],
                owner: Some("whoever publishes this repository".to_string()),
                next: "the next step".to_string(),
                fields: vec![
                    ("found".to_string(), found_field),
                    ("expected".to_string(), OutValue::Text(EXPECTED.to_string())),
                    ("pushed".to_string(), OutValue::Bool(false)),
                ],
            },
            "{name}"
        );
    }
}
