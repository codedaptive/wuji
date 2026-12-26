// codechi:test zut
use super::missing_branch_report;
use verbs::report::{ExitCode, Holder, Report};

#[test]
fn missing_branch_reports_name_the_owner_and_next_step() {
    let rows = [
        (
            "status", "refs/heads/zone/core", true, Holder::Request,
            "the branch refs/heads/zone/core does not exist",
            "the zone's coordinator", "have the zone made, then ccwuji status",
        ),
        (
            "need", "refs/heads/req/core/fix-1", false, Holder::Request,
            "the branch refs/heads/req/core/fix-1 does not exist",
            "this request", "make the request folder again, then ccwuji need",
        ),
        (
            "save-push", "refs/heads/topic", false, Holder::Checkout,
            "the branch refs/heads/topic does not exist",
            "this checkout", "make the checkout again with ccwuji folder new, then ccwuji save-push",
        ),
    ];
    for (verb, refname, zone, holder, line, owner, next) in rows {
        assert_eq!(
            missing_branch_report(verb, refname, zone, holder),
            Report {
                verb: verb.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![line.to_string()],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{holder:?} {refname}"
        );
    }
}
