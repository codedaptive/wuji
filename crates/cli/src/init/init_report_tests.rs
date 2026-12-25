// codechi:test rit
//! init_report: written, replaced and already-done are exit 0 with the folder step as next; refused is exit 3
//! naming the keys and owned by the existing config; every arm carries config_path. Without an evidence rule the
//! three done arms add the no-rule line and name the --require flags as next; refused is the same either way. A
//! shared core.hooksPath adds its line last on a done arm and its object as shared_hooks; shared_hooks is null
//! without one.

use std::path::{Path, PathBuf};

use land::SharedHooksPath;
use wuji_types::ConfigScope;

use super::{init_report, InitDecision};
use crate::report::{ExitCode, OutValue, Report};

const PATH: &str = "/r/.git/wuji/config.json";

fn path_field() -> Vec<(String, OutValue)> {
    vec![("config_path".to_string(), OutValue::Text(PATH.to_string())), ("shared_hooks".to_string(), OutValue::Null)]
}

#[test]
fn write_is_written() {
    assert_eq!(
        init_report(&InitDecision::Write, Path::new(PATH), true, None),
        Report {
            verb: "init".to_string(),
            exit: ExitCode::Done,
            outcome: "written".to_string(),
            lines: vec!["wrote the Wuji config /r/.git/wuji/config.json".to_string()],
            owner: None,
            next: "ccwuji folder zone <zone> <path>".to_string(),
            fields: path_field(),
        }
    );
}

#[test]
fn replace_is_replaced_naming_the_keys() {
    let decision = InitDecision::Replace { keys: vec!["remote".to_string(), "zones".to_string()] };
    let report = init_report(&decision, Path::new(PATH), true, None);
    assert_eq!(report.exit as i32, 0);
    assert_eq!(report.outcome, "replaced");
    assert_eq!(report.lines, vec!["replaced the Wuji config /r/.git/wuji/config.json; changed: remote, zones".to_string()]);
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "ccwuji folder zone <zone> <path>");
    assert_eq!(report.fields, path_field());
}

#[test]
fn already_done_changes_nothing() {
    let report = init_report(&InitDecision::AlreadyDone, Path::new(PATH), true, None);
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "already-done");
    assert_eq!(
        report.lines,
        vec![
            "nothing changed".to_string(),
            "the Wuji config /r/.git/wuji/config.json already holds these values".to_string(),
        ]
    );
    assert_eq!(report.next, "ccwuji folder zone <zone> <path>");
    assert_eq!(report.fields, path_field());
}

#[test]
fn refused_names_the_keys_and_the_owner() {
    let decision = InitDecision::Refused { keys: vec!["origin_branch".to_string(), "cap_bytes".to_string()] };
    for rule_set in [true, false] {
        assert_eq!(
            init_report(&decision, Path::new(PATH), rule_set, None),
            Report {
                verb: "init".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the Wuji config /r/.git/wuji/config.json holds other values for: origin_branch, cap_bytes"
                        .to_string(),
                    "nothing changed".to_string(),
                ],
                owner: Some("the existing config at /r/.git/wuji/config.json".to_string()),
                next: "ccwuji init with the same values, or add --replace".to_string(),
                fields: path_field(),
            },
            "rule_set {rule_set}"
        );
    }
}

#[test]
fn no_evidence_rule_adds_its_line_and_names_the_require_flags() {
    const NO_RULE: &str = "no evidence rule is set: land and publish refuse until one is";
    let rows = [
        (InitDecision::Write, "written", vec!["wrote the Wuji config /r/.git/wuji/config.json", NO_RULE]),
        (
            InitDecision::Replace { keys: vec!["evidence".to_string()] },
            "replaced",
            vec!["replaced the Wuji config /r/.git/wuji/config.json; changed: evidence", NO_RULE],
        ),
        (
            InitDecision::AlreadyDone,
            "already-done",
            vec!["nothing changed", "the Wuji config /r/.git/wuji/config.json already holds these values", NO_RULE],
        ),
    ];
    for (decision, outcome, lines) in rows {
        assert_eq!(
            init_report(&decision, Path::new(PATH), false, None),
            Report {
                verb: "init".to_string(),
                exit: ExitCode::Done,
                outcome: outcome.to_string(),
                lines: lines.iter().map(|l| l.to_string()).collect(),
                owner: None,
                next: "ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none"
                    .to_string(),
                fields: path_field(),
            },
            "{outcome}"
        );
    }
}

#[test]
fn a_shared_hooks_path_adds_its_line_last_and_its_object() {
    const SHARED: &str = "core.hooksPath is set in the global git config (/home/u/.gitconfig), shared with other \
                          repositories: ccwuji guard install will refuse it; ccwuji guard status says how to give this \
                          repository its own";
    const NO_RULE: &str = "no evidence rule is set: land and publish refuse until one is";
    let shared = SharedHooksPath {
        value: PathBuf::from("~/hooks"),
        scope: ConfigScope::Global,
        origin: PathBuf::from("/home/u/.gitconfig"),
        folder: PathBuf::from("/home/u/hooks"),
    };
    let fields = vec![
        ("config_path".to_string(), OutValue::Text(PATH.to_string())),
        (
            "shared_hooks".to_string(),
            OutValue::Object(vec![
                ("hooks_path".to_string(), OutValue::Text("~/hooks".to_string())),
                ("scope".to_string(), OutValue::Text("global".to_string())),
                ("origin".to_string(), OutValue::Text("/home/u/.gitconfig".to_string())),
            ]),
        ),
    ];
    let rows = [
        (true, vec!["wrote the Wuji config /r/.git/wuji/config.json", SHARED], "ccwuji folder zone <zone> <path>"),
        (
            false,
            vec!["wrote the Wuji config /r/.git/wuji/config.json", NO_RULE, SHARED],
            "ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none",
        ),
    ];
    for (rule_set, lines, next) in rows {
        assert_eq!(
            init_report(&InitDecision::Write, Path::new(PATH), rule_set, Some(&shared)),
            Report {
                verb: "init".to_string(),
                exit: ExitCode::Done,
                outcome: "written".to_string(),
                lines: lines.iter().map(|l| l.to_string()).collect(),
                owner: None,
                next: next.to_string(),
                fields: fields.clone(),
            },
            "rule_set {rule_set}"
        );
    }
}
