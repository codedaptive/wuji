// codechi:test zit

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use super::run_restore;
use crate::args::ParsedArgs;
use verbs::args::find_verb;
use verbs::config::Config;
use verbs::report::{ExitCode, Report};
use crate::shell::ShellContext;

const RESTORE_USAGE: &str =
    "ccwuji restore <op id> <full ref name>... --actor <name> [--key <operation key>] [--json]";

fn context(rest: &[&str]) -> ShellContext {
    let config = Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 5_242_880,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        hotfix: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    };
    ShellContext {
        args: ParsedArgs {
            verb: find_verb("restore").expect("restore is a verb"),
            rest: rest.iter().map(ToString::to_string).collect(),
            dash_dash: None,
            json: false,
            key: None,
            actor: Some("harness-1".to_string()),
        },
        actor: "harness-1".to_string(),
        folder: None,
        config: Some(config),
        protected: Vec::new(),
        folders_wait: Duration::ZERO,
    }
}

fn usage(rest: &[&str]) -> Report {
    let report = run_restore(&context(rest), Path::new("/nonexistent/wuji-run-restore-zut"));
    assert_eq!(report.verb, "restore");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.outcome, "usage");
    assert_eq!(report.next, RESTORE_USAGE);
    assert_eq!(report.owner, None);
    assert!(report.fields.is_empty());
    report
}

#[test]
fn no_op_id_is_restores_usage() {
    assert_eq!(usage(&[]).lines[0], "restore needs an op id, then at least one full ref name");
}

#[test]
fn an_op_id_with_no_ref_is_restores_usage() {
    assert_eq!(usage(&["op-1"]).lines[0], "restore needs at least one full ref name after the op id");
}

#[test]
fn refs_of_two_zones_are_restores_usage_naming_both() {
    let line = &usage(&["op-1", "refs/heads/zone/core", "refs/heads/req/cli/fix-1"]).lines[0];
    assert!(line.contains("refs/heads/zone/core"), "{line}");
    assert!(line.contains("refs/heads/req/cli/fix-1"), "{line}");
}

#[test]
fn a_zone_ref_with_a_landing_ref_is_restores_usage_naming_both() {
    let line = &usage(&["op-1", "refs/heads/integration", "refs/wuji/snap/core/fix-1"]).lines[0];
    assert!(line.contains("refs/heads/integration"), "{line}");
    assert!(line.contains("refs/wuji/snap/core/fix-1"), "{line}");
}

#[test]
fn a_landing_branch_not_set_is_bad_config_naming_the_key_and_its_flag() {
    let rows = [
        (None, Some("integration"), "origin_branch", "ccwuji init --origin <branch> --replace"),
        (Some("main"), None, "integration_branch", "ccwuji init --integration <branch> --replace"),
    ];
    for (origin, integration, key, next) in rows {
        let mut context = context(&["op-1", "refs/heads/zone/core"]);
        let config = context.config.as_mut().expect("the context holds a config");
        config.origin_branch = origin.map(str::to_string);
        config.integration_branch = integration.map(str::to_string);
        let report = run_restore(&context, Path::new("/nonexistent/wuji-run-restore-zut"));
        assert_eq!(report.verb, "restore", "{key}");
        assert_eq!(report.exit, ExitCode::Usage, "{key}");
        assert_eq!(report.outcome, "bad-config", "{key}");
        assert_eq!(report.lines, [format!("{key} is not set in the Wuji config"), "nothing ran".to_string()]);
        assert_eq!(report.next, next);
    }
}

#[test]
fn a_ref_of_no_zone_and_not_landing_is_restores_usage_naming_it() {
    let line = &usage(&["op-1", "refs/heads/feature/x"]).lines[0];
    assert!(line.contains("refs/heads/feature/x"), "{line}");
}
