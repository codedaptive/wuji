// codechi:test zut
use std::path::Path;

use wuji_types::GuardError;

use super::guard_file_refusal;
use verbs::report::ExitCode;

#[test]
fn guard_file_refusal_cases() {
    for (bad, outcome, line, next) in [
        (
            None,
            "no-guard-config",
            "there is no guard.json under wuji, so no branch is protected and nothing moved",
            "ccwuji guard install --actor <name>",
        ),
        (
            Some(GuardError::BadConfig { path: "guard.json".into(), why: "bad list".into() }),
            "bad-config",
            "guard.json is not a Wuji guard config: bad list; nothing moved",
            "mend or remove guard.json by hand, then ccwuji guard install --actor <name>",
        ),
    ] {
        let report = guard_file_refusal(Path::new(""), bad.as_ref());
        assert_eq!(report.verb, "promote");
        assert_eq!(report.exit, ExitCode::Usage);
        assert_eq!(report.outcome, outcome);
        assert_eq!(report.lines, [line]);
        assert_eq!(report.owner.as_deref(), Some("the harness that installs the guard"));
        assert_eq!(report.next, next);
        assert!(report.fields.is_empty());
    }
}
