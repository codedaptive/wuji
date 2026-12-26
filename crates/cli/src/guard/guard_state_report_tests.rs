// codechi:test rit
use std::path::{Path, PathBuf};

use wuji_types::{ConfigScope, GuardState, HookState, LandRefs, SharedHooksPath};

use super::guard_state_report;
use verbs::report::{ExitCode, OutValue, Report};

const HOOKS_DIR: &str = "/r/.git/hooks";

fn hook(name: &str) -> String {
    Path::new(HOOKS_DIR).join(name).display().to_string()
}

fn foreign(name: &str) -> String {
    format!("{} is a hook Wuji did not write; Wuji never overwrites one", hook(name))
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

fn refs(origin: &str, integration: &str, remote: &str) -> LandRefs {
    LandRefs {
        origin_branch: origin.to_string(),
        integration_branch: integration.to_string(),
        remote: remote.to_string(),
    }
}

fn config_refs() -> LandRefs {
    refs("main", "integration", "origin")
}

fn state(refs: Option<LandRefs>, reference_transaction: HookState, pre_push: HookState) -> GuardState {
    GuardState {
        refs,
        protected: Vec::new(),
        hooks_dir: PathBuf::from(HOOKS_DIR),
        reference_transaction,
        pre_push,
        shared: None,
        relative: None,
    }
}

fn common() -> &'static Path {
    Path::new("/r/.git")
}

#[test]
fn a_foreign_reference_transaction_is_refused_naming_its_path() {
    let report = guard_state_report(&state(None, HookState::Foreign, HookState::Missing), Some(&config_refs()), common());
    assert_eq!(
        report,
        Report {
            verb: "guard".to_string(),
            exit: ExitCode::Refused,
            outcome: "foreign-hook".to_string(),
            lines: vec![foreign("reference-transaction")],
            owner: Some("the repository's own hooks".to_string()),
            next: "move the repository's own hooks to their own folder, then ccwuji guard install --actor <name> \
                   --chain <that folder>"
                .to_string(),
            fields: vec![
                ("hooks_dir".to_string(), text("/r/.git/hooks")),
                ("reference_transaction".to_string(), text("foreign")),
                ("pre_push".to_string(), text("missing")),
                ("origin_branch".to_string(), OutValue::Null),
                ("integration_branch".to_string(), OutValue::Null),
                ("remote".to_string(), OutValue::Null),
                ("protected".to_string(), OutValue::Texts(vec![])),
                ("shared".to_string(), OutValue::Null),
                ("relative".to_string(), OutValue::Null),
            ],
        }
    );
}

#[test]
fn both_hooks_foreign_name_both() {
    let found = state(Some(config_refs()), HookState::Foreign, HookState::Foreign);
    let report = guard_state_report(&found, Some(&config_refs()), common());
    assert_eq!(report.outcome, "foreign-hook");
    assert_eq!(
        report.lines,
        vec![
            foreign("reference-transaction"),
            foreign("pre-push"),
        ]
    );
}

#[test]
fn a_foreign_pre_push_beside_a_wuji_reference_transaction_is_refused() {
    let report = guard_state_report(&state(Some(config_refs()), HookState::Wuji, HookState::Foreign), Some(&config_refs()), common());
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(
        report.lines,
        vec![foreign("pre-push")]
    );
}

#[test]
fn in_place_is_installed_naming_the_hooks_folder_and_branches() {
    let report = guard_state_report(&state(Some(config_refs()), HookState::Wuji, HookState::Wuji), Some(&config_refs()), common());
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "installed");
    assert_eq!(
        report.lines,
        vec![
            "the guard is installed in /r/.git/hooks".to_string(),
            "it guards refs/heads/integration and refs/heads/main, and pushes of them to origin".to_string(),
        ]
    );
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "nothing to do: git now refuses moves of integration and main that Wuji did not make");
    assert_eq!(report.fields[3], ("origin_branch".to_string(), text("main")));
}

#[test]
fn an_untouched_repository_names_both_hooks_and_guard_json_missing() {
    assert_eq!(
        guard_state_report(&state(None, HookState::Missing, HookState::Missing), Some(&config_refs()), common()),
        Report {
            verb: "guard".to_string(),
            exit: ExitCode::Done,
            outcome: "not-installed".to_string(),
            lines: vec![
                "the guard is not installed in /r/.git/hooks as the Wuji config asks".to_string(),
                "the reference-transaction hook is missing from /r/.git/hooks".to_string(),
                "the pre-push hook is missing from /r/.git/hooks".to_string(),
                "there is no guard.json, so the guard has no branches to check".to_string(),
            ],
            owner: None,
            next: "ccwuji guard install --actor <name>".to_string(),
            fields: vec![
                ("hooks_dir".to_string(), text("/r/.git/hooks")),
                ("reference_transaction".to_string(), text("missing")),
                ("pre_push".to_string(), text("missing")),
                ("origin_branch".to_string(), OutValue::Null),
                ("integration_branch".to_string(), OutValue::Null),
                ("remote".to_string(), OutValue::Null),
                ("protected".to_string(), OutValue::Texts(vec![])),
                ("shared".to_string(), OutValue::Null),
                ("relative".to_string(), OutValue::Null),
            ],
        }
    );
}

#[test]
fn one_missing_hook_is_named_alone() {
    let report = guard_state_report(&state(Some(config_refs()), HookState::Wuji, HookState::Missing), Some(&config_refs()), common());
    assert_eq!(report.outcome, "not-installed");
    assert_eq!(
        report.lines,
        vec![
            "the guard is not installed in /r/.git/hooks as the Wuji config asks".to_string(),
            "the pre-push hook is missing from /r/.git/hooks".to_string(),
        ]
    );
}

#[test]
fn a_guard_json_for_other_branches_names_both_sets() {
    let written = refs("main", "integration", "origin");
    let report = guard_state_report(
        &state(Some(written), HookState::Wuji, HookState::Wuji),
        Some(&refs("release", "develop", "upstream")),
        common(),
    );
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "not-installed");
    assert_eq!(
        report.lines,
        vec![
            "the guard is not installed in /r/.git/hooks as the Wuji config asks".to_string(),
            "guard.json guards refs/heads/integration and refs/heads/main and pushes to origin, but the Wuji config \
             names refs/heads/develop and refs/heads/release and pushes to upstream"
                .to_string(),
        ]
    );
    assert_eq!(report.next, "ccwuji guard install --actor <name>");
    assert_eq!(report.fields[3], ("origin_branch".to_string(), text("main")));
}

#[test]
fn a_config_naming_no_branches_is_judged_by_the_hooks_and_guard_json_alone() {
    let not_installed = "the guard is not installed in /r/.git/hooks as the Wuji config asks";
    let rows = [
        (
            "both hooks and guard.json",
            state(Some(refs("release", "develop", "upstream")), HookState::Wuji, HookState::Wuji),
            "installed",
            vec![
                "the guard is installed in /r/.git/hooks",
                "it guards refs/heads/develop and refs/heads/release, and pushes of them to upstream",
            ],
            text("release"),
        ),
        (
            "a hook missing",
            state(Some(refs("release", "develop", "upstream")), HookState::Wuji, HookState::Missing),
            "not-installed",
            vec![not_installed, "the pre-push hook is missing from /r/.git/hooks"],
            text("release"),
        ),
        (
            "no guard.json",
            state(None, HookState::Wuji, HookState::Wuji),
            "not-installed",
            vec![not_installed, "there is no guard.json, so the guard has no branches to check"],
            OutValue::Null,
        ),
    ];
    for (name, found, outcome, lines, origin) in rows {
        let report = guard_state_report(&found, None, common());
        assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Done, outcome), "{name}");
        assert_eq!(report.lines, lines, "{name}");
        assert_eq!(report.fields[3], ("origin_branch".to_string(), origin), "{name}");
    }
}

#[test]
fn shared_and_relative_join_each_case() {
    let shared = SharedHooksPath {
        value: PathBuf::from("/home/u/hooks"),
        scope: ConfigScope::Global,
        origin: PathBuf::from("/home/u/.gitconfig"),
        folder: PathBuf::from("/home/u/hooks"),
    };
    let shared_object = OutValue::Object(vec![
        ("hooks_path".to_string(), text("/home/u/hooks")),
        ("scope".to_string(), text("global")),
        ("origin".to_string(), text("/home/u/.gitconfig")),
        ("folder".to_string(), text("/home/u/hooks")),
        ("own_folder".to_string(), text(if cfg!(windows) { "/r/.git\\hooks" } else { "/r/.git/hooks" })),
    ]);
    let with = |mut found: GuardState, shared: Option<SharedHooksPath>, relative: Option<&str>| {
        found.shared = shared;
        found.relative = relative.map(PathBuf::from);
        found
    };
    let mut protected = state(Some(config_refs()), HookState::Wuji, HookState::Wuji);
    protected.protected = vec!["stable".into(), "beta".into()];
    let rows = [
        (
            with(state(None, HookState::Foreign, HookState::Missing), Some(shared.clone()), None),
            ExitCode::Refused,
            "foreign-hook",
            shared_object.clone(),
            OutValue::Null,
            vec![foreign("reference-transaction")],
        ),
        (
            with(protected, Some(shared.clone()), None),
            ExitCode::Done,
            "shared-hooks-folder",
            shared_object.clone(),
            OutValue::Null,
            vec![
                "core.hooksPath is \"/home/u/hooks\", set in the global git config (/home/u/.gitconfig): every \
                 repository that uses that config shares the hooks folder /home/u/hooks"
                    .to_string(),
                "the guard's hooks there would run in each of those repositories, and in each one where Wuji is not \
                 set up git would refuse every ref update, every commit and even git init"
                    .to_string(),
                "to guard this repository alone, give it a hooks folder of its own; --chain <folder> keeps the shared \
                 folder's hooks running here after the guard allows a move"
                    .to_string(),
                "the guard's hooks are in that shared folder now".to_string(),
                "protected branches: stable, beta".to_string(),
            ],
        ),
        (
            with(state(None, HookState::Missing, HookState::Missing), None, Some("myhooks")),
            ExitCode::Done,
            "not-installed",
            OutValue::Null,
            text("myhooks"),
            vec![
                "the guard is not installed in /r/.git/hooks as the Wuji config asks".to_string(),
                "the reference-transaction hook is missing from /r/.git/hooks".to_string(),
                "the pre-push hook is missing from /r/.git/hooks".to_string(),
                "there is no guard.json, so the guard has no branches to check".to_string(),
                "core.hooksPath is \"myhooks\", not an absolute path: git resolves a relative hooks path in each \
                 folder, so one install cannot guard them all"
                    .to_string(),
                "nothing was written".to_string(),
            ],
        ),
    ];
    for (found, exit, outcome, shared_field, relative_field, lines) in rows {
        let report = guard_state_report(&found, Some(&config_refs()), common());
        assert_eq!((report.exit, report.outcome.as_str()), (exit, outcome), "{outcome}");
        assert_eq!(report.lines, lines, "{outcome}");
        assert_eq!(
            report.fields[7..],
            [("shared".to_string(), shared_field), ("relative".to_string(), relative_field)],
            "{outcome}"
        );
    }
}
