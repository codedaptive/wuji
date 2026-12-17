// codechi:test zut
use gitio::{Oid, PushRefusal};
use land::LandRefs;

use super::hotfix_push_refused_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn hotfix_push_refused_report_names_the_refusal_and_repeats_the_hotfix() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let hotfix = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    let rows = [
        (
            PushRefusal::Other("the origin's rule lacks ccjin-proven".to_string()),
            "the origin's rule lacks ccjin-proven",
            "origin refused refs/heads/main: the origin's rule lacks ccjin-proven",
            "clear what origin refused (the origin's rule lacks ccjin-proven), then ccwuji publish-hotfix \
             3333333333333333333333333333333333333333 --actor <name>",
        ),
        (
            PushRefusal::Hook,
            "a hook on the remote declined it",
            "origin refused refs/heads/main: a hook on the remote declined it",
            "clear what origin refused (a hook on the remote declined it), then ccwuji publish-hotfix \
             3333333333333333333333333333333333333333 --actor <name>",
        ),
    ];
    for (refusal, words, line, next) in rows {
        assert_eq!(
            hotfix_push_refused_report(&refs, "refs/heads/main", &refusal, &hotfix),
            Report {
                verb: "publish-hotfix".to_string(),
                exit: ExitCode::Refused,
                outcome: "push-refused".to_string(),
                lines: vec![line.to_string()],
                owner: Some("the remote origin".to_string()),
                next: next.to_string(),
                fields: vec![
                    ("refname".to_string(), OutValue::Text("refs/heads/main".to_string())),
                    ("refusal".to_string(), OutValue::Text(words.to_string())),
                    ("pushed".to_string(), OutValue::Bool(false)),
                ],
            },
            "{refusal:?}"
        );
    }
}
