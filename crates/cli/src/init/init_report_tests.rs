// codechi:test rit

use std::path::{Path, PathBuf};

use wuji_types::{ConfigScope, SharedHooksPath};

use super::{init_report, InitDecision};
use verbs::report::{ExitCode, OutValue, Report};

const PATH: &str = "/r/.git/wuji/config.json";

fn path_field() -> Vec<(String, OutValue)> {
    vec![("config_path".to_string(), OutValue::Text(PATH.to_string())), ("shared_hooks".to_string(), OutValue::Null)]
}

#[test]
fn write_is_written() {
    assert_eq!(
        init_report(&InitDecision::Write, Path::new(PATH), None),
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
    let report = init_report(&decision, Path::new(PATH), None);
    assert_eq!(report.exit as i32, 0);
    assert_eq!(report.outcome, "replaced");
    assert_eq!(report.lines, vec!["replaced the Wuji config /r/.git/wuji/config.json; changed: remote, zones".to_string()]);
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "ccwuji folder zone <zone> <path>");
    assert_eq!(report.fields, path_field());
}

#[test]
fn already_done_changes_nothing() {
    let report = init_report(&InitDecision::AlreadyDone, Path::new(PATH), None);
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
    assert_eq!(
        init_report(&decision, Path::new(PATH), None),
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
    );
}

#[test]
fn a_shared_hooks_path_adds_its_line_last_and_its_object() {
    const SHARED: &str = "core.hooksPath is set in the global git config (/home/u/.gitconfig), shared with other \
                          repositories: ccwuji guard install will refuse it; ccwuji guard status says how to give this \
                          repository its own";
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
    assert_eq!(
        init_report(&InitDecision::Write, Path::new(PATH), Some(&shared)),
        Report {
            verb: "init".to_string(),
            exit: ExitCode::Done,
            outcome: "written".to_string(),
            lines: vec!["wrote the Wuji config /r/.git/wuji/config.json".to_string(), SHARED.to_string()],
            owner: None,
            next: "ccwuji folder zone <zone> <path>".to_string(),
            fields,
        },
    );
}
