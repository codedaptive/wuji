// codechi:test zut

use wuji_types::{GitError, Oid};
use land::{PolicyRefusal, ReleaseError};

use super::release_error_report;
use verbs::report::ExitCode;

const D: &str = "dddddddddddddddddddddddddddddddddddddddd";

#[test]
fn release_error_report_answers_each_land_error() {
    let rows: Vec<(&str, ReleaseError, ExitCode, &str, &str, &str)> = vec![
        (
            "no policy: exit 2 with the policy line and the sample as next",
            ReleaseError::Policy(PolicyRefusal::NoPolicy {
                branch: "main".to_string(),
                commit: Oid::parse(D).unwrap(),
            }),
            ExitCode::Usage,
            "no-release-policy",
            "this repository has no .wuji/release.toml at main (dddddddddddddddddddddddddddddddddddddddd), so \
             add-release has no line names or remotes; nothing ran",
            "ccwuji add-release --sample develop-candidate > .wuji/release.toml, edit it, commit it to main, then \
             repeat",
        ),
        (
            "bad policy: exit 2 naming the key and the rule, next naming the key",
            ReleaseError::Policy(PolicyRefusal::BadPolicy {
                key: "publish.remotes".to_string(),
                rule: "publish.remotes is a list of remote names".to_string(),
            }),
            ExitCode::Usage,
            "bad-release-policy",
            ".wuji/release.toml breaks a rule at publish.remotes: publish.remotes is a list of remote names",
            "fix publish.remotes in .wuji/release.toml, commit it, then repeat",
        ),
        (
            "missing origin",
            ReleaseError::RefMissing { refname: "refs/heads/main".to_string() },
            ExitCode::Refused,
            "refused",
            "refs/heads/main does not exist; nothing was read or written",
            "create refs/heads/main, then repeat",
        ),
        (
            "a git error is a failure carrying git's text",
            ReleaseError::Git(GitError::refusal(Vec::new(), "refs/heads/main does not exist".to_string())),
            ExitCode::Failure,
            "failed",
            "refs/heads/main does not exist",
            "repeat the same command",
        ),
    ];
    for (case, error, exit, outcome, line, next) in rows {
        let report = release_error_report("releases", &error);
        assert_eq!(report.verb, "releases", "{case}");
        assert_eq!(report.exit, exit, "{case}");
        assert_eq!(report.outcome, outcome, "{case}");
        if case == "missing origin" {
            assert_eq!(report.lines, vec![line], "{case}");
        } else {
            assert!(report.lines.iter().any(|said| said.contains(line)), "{case}: {:?}", report.lines);
        }
        assert_eq!(report.next, next, "{case}");
    }
}
