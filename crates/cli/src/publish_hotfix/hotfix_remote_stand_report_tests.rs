// codechi:test zut
use super::hotfix_remote_stand_report;
use verbs::report::{ExitCode, Report};
use wuji_types::{LandRefs, Oid};

#[test]
fn hotfix_remote_stand_report_cases() {
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let hotfix = Oid::parse("4b825dc642cb6eb9a060e54bf8d69288fbee4904").unwrap();
    let found = Oid::parse("e69de29bb2d1d6434b8b29ae775ad8c2e48c5391").unwrap();
    let expected = Oid::parse("3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90").unwrap();
    let rows = [
        (
            "diverged",
            true,
            "remote-diverged",
            "decide which line stands (Wuji moves origin only forward), then ccwuji publish-hotfix \
             4b825dc642cb6eb9a060e54bf8d69288fbee4904 --actor <name>",
        ),
        (
            "behind",
            false,
            "remote-behind",
            "ccwuji publish-hotfix 4b825dc642cb6eb9a060e54bf8d69288fbee4904 --catch-up --actor <name>, \
             to push the unpushed commits with the fix, once they are meant for the remote",
        ),
    ];
    for (name, diverged, outcome, next) in rows {
        let report: Report = hotfix_remote_stand_report(&refs, &hotfix, Some(&found), &expected, diverged);
        assert_eq!(
            (
                report.verb.as_str(),
                report.exit,
                report.outcome.as_str(),
                report.lines[1].as_str(),
                report.owner.as_deref(),
                report.next.as_str(),
            ),
            (
                "publish-hotfix",
                ExitCode::Refused,
                outcome,
                "nothing was pushed or moved",
                Some("whoever publishes this repository"),
                next,
            ),
            "{name}",
        );
    }
}
