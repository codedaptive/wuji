// codechi:test zut

use super::release_view_fixture::release_view_fixture;
use super::{add_release_report, ReleaseOutcome, ReleaseView};
use verbs::report::ExitCode;

const PINNED: &str = "ccwuji add-release --version 1.3 --from develop=a1a1 --from candidate=b2b2 --policy-at p0p0";
const NOTE: &str = "the policy at main (m1m1) differs from --policy-at p0p0: remotes now origin, backup";
const GUARDED: &str = "a guarded branch on origin may have changed after the push began: read the line with ccwuji \
                       releases before treating it as whole";
const PLAN: [&str; 7] = [
    "version 1.3",
    "develop develop-1.3.x starts at a1a1",
    "candidate candidate-1.3.x starts at b2b2",
    "policy commit p0p0",
    "local: develop-1.3.x created at a1a1, candidate-1.3.x stale at c3c3",
    "origin: develop-1.3.x present at a1a1, candidate-1.3.x absent",
    "created develop-1.3.x at a1a1 on local",
];

fn push_failed_on_origin() -> ReleaseView {
    let mut view = ReleaseView {
        said: vec!["origin refused the push".to_string()],
        next: Some(PINNED.to_string()),
        reason: Some("fatal: the remote hung up".to_string()),
        line_whole_at_read: false,
        guarded_on: vec!["origin".to_string()],
        policy_note: Some(NOTE.to_string()),
        ..release_view_fixture()
    };
    view.stores[1].result = Some(ReleaseOutcome::PushFailed);
    view
}

fn plan_then(more: &[&str]) -> Vec<String> {
    PLAN.iter().chain(more).map(|line| line.to_string()).collect()
}

#[test]
fn add_release_report_answers_the_worst_result_with_the_plan_and_what_land_said() {
    let whole = ReleaseView { guarded_on: vec!["origin".to_string()], ..release_view_fixture() };
    let pinned = ReleaseView { outcome: ReleaseOutcome::PinConflict, next: Some(PINNED.to_string()), ..whole.clone() };
    let rows: Vec<(&str, ReleaseView, ExitCode, &str, Vec<String>, String)> = vec![
        (
            "a store's push failed",
            push_failed_on_origin(),
            ExitCode::Failure,
            "push-failed",
            plan_then(&["origin refused the push", NOTE, GUARDED, "fatal: the remote hung up"]),
            format!("check git's line above and what origin holds now, then {PINNED}"),
        ),
        ("opened and whole at read", whole, ExitCode::Done, "opened", plan_then(&[]), "ccwuji releases --actor bob".to_string()),
        ("the run's own refusal", pinned, ExitCode::Refused, "pin-conflict", plan_then(&[]), PINNED.to_string()),
    ];
    let keys = ["version", "policy_commit", "roles", "stores", "created", "line_whole_at_read", "reason"];
    for (name, view, exit, outcome, lines, next) in rows {
        let report = add_release_report(&view);
        assert_eq!(report.verb, "add-release", "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.lines, lines, "{name}");
        assert_eq!(report.owner, None, "{name}");
        assert_eq!(report.next, next, "{name}");
        assert_eq!(report.fields.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), keys, "{name}");
    }
}
