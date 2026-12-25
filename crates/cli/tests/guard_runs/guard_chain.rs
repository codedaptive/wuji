// codechi:test rit
//! Chained guard hooks through the ccwuji binary in disposable repositories.
//! Not covered here: chain argument parse errors, bad guard config, non-runnable or non-hook names,
//! start failures and git read failures.

#[cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path};
#[cfg(unix)]
use crate::{guard_fixture::Guard, json::check};
#[cfg(unix)]
use wuji_api::GitRepo;

#[cfg(unix)]
const NEXT: &str = "move the repository's own hooks to their own folder, then ccwuji guard install --actor <name> \
    --chain <that folder>";

#[cfg(unix)]
fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
fn chain(g: &Guard, name: &str, body: &str) {
    let dir = g.f.git.repo().join("own-hooks");
    fs::create_dir_all(&dir).unwrap();
    script(&dir.join(name), body);
}

#[cfg(unix)]
fn install(g: &Guard, folder: &str, outcome: &str) {
    check(g.ccwuji(&["--actor", "harness", "--json", "guard", "install", "--chain", folder]),
        "guard", 0, outcome);
}

#[cfg(unix)]
fn record_script(g: &Guard, code: i32) -> String {
    format!("printf '%s\\n' \"$@\" > '{}'\ncat > '{}'\nprintf 'chain output\\n'\nexit {code}",
        g.f.root.join("args").display(), g.f.root.join("stdin").display())
}

#[cfg(unix)]
#[test]
fn chain_install_writes_hooks_and_tracks_changes() {
    let g = Guard::new();
    chain(&g, "post-commit", "exit 0");
    install(&g, "own-hooks", "installed");
    assert_eq!(fs::read_to_string(g.f.common.join("hooks/post-commit")).unwrap(),
        "#!/bin/sh\nexec ccwuji guard-hook post-commit \"$@\"\n");
    install(&g, "own-hooks", "already-installed");
    fs::create_dir(g.f.git.repo().join("other-hooks")).unwrap();
    install(&g, "other-hooks", "installed");
    install(&g, "own-hooks", "installed");
    check(g.ccwuji(&["--actor", "harness", "--json", "guard", "install"]), "guard", 0, "installed");
}

#[cfg(unix)]
#[test]
fn chain_status_names_installed_and_unrun_hooks() {
    let g = Guard::new();
    chain(&g, "post-commit", "exit 0");
    install(&g, "own-hooks", "installed");
    let status = || check(g.ccwuji(&["--actor", "harness", "--json", "guard", "status"]), "guard", 0, "installed");
    let report = status();
    assert_eq!(report.text("chain"), "own-hooks");
    assert!(report.strings("chain_unrun").is_empty());
    assert!(report.strings("lines").contains(&"chain own-hooks".to_string()));
    chain(&g, "post-merge", "exit 0");
    let report = status();
    assert_eq!(report.text("chain"), "own-hooks");
    assert_eq!(report.strings("chain_unrun"), ["post-merge"]);
    assert!(report.strings("lines").contains(&"no hook of Wuji's runs own-hooks/post-merge".to_string()));
    assert_eq!(report.text("next"), "ccwuji guard install --actor <name> --chain own-hooks");
}

#[cfg(unix)]
#[test]
fn allowed_reference_transaction_passes_arguments_input_output_and_exit() {
    let g = Guard::new();
    chain(&g, "reference-transaction", &record_script(&g, 7));
    install(&g, "own-hooks", "installed");
    let input = format!("{} {} refs/heads/free\n", g.f.base, g.new);
    let output = g.hook(&["--json", "guard-hook", "reference-transaction", "prepared"], input.as_bytes());
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert_eq!(output.stdout, b"chain output\n");
    assert!(output.stderr.is_empty());
    assert_eq!(fs::read(g.f.root.join("args")).unwrap(), b"prepared\n");
    assert_eq!(fs::read(g.f.root.join("stdin")).unwrap(), input.as_bytes());
}

#[cfg(unix)]
#[test]
fn other_hook_passes_arguments_input_output_and_exit() {
    let g = Guard::new();
    chain(&g, "post-commit", &record_script(&g, 9));
    install(&g, "own-hooks", "installed");
    let output = g.hook(&["--json", "guard-hook", "post-commit", "a", "b"], b"input\0bytes\n");
    assert_eq!(output.status.code(), Some(9), "{output:?}");
    assert_eq!(output.stdout, b"chain output\n");
    assert!(output.stderr.is_empty());
    assert_eq!(fs::read(g.f.root.join("args")).unwrap(), b"a\nb\n");
    assert_eq!(fs::read(g.f.root.join("stdin")).unwrap(), b"input\0bytes\n");
}

#[cfg(unix)]
#[test]
fn other_hook_without_chain_or_config() {
    let g = Guard::new();
    let output = g.hook(&["--json", "guard-hook", "post-commit", "a"], b"input\n");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    fs::remove_file(g.f.common.join("wuji/guard.json")).unwrap();
    check(g.hook(&["--json", "guard-hook", "post-commit", "a"], b"input\n"), "guard-hook", 2, "no-guard-config");
}

#[cfg(unix)]
#[test]
fn refused_reference_transaction_does_not_run_chain() {
    let g = Guard::new();
    chain(&g, "reference-transaction", &record_script(&g, 7));
    install(&g, "own-hooks", "installed");
    let input = format!("{} {} refs/heads/integration\n", g.f.base, g.new);
    check(g.hook(&["--json", "guard-hook", "reference-transaction", "prepared"], input.as_bytes()),
        "guard-hook", 3, "refused");
    assert!(!g.f.root.join("args").exists());
}

#[cfg(unix)]
#[test]
fn signal_killed_chain_reports_failure() {
    let g = Guard::new();
    chain(&g, "post-commit", "kill -9 $$");
    install(&g, "own-hooks", "installed");
    let report = check(g.hook(&["--json", "guard-hook", "post-commit"], b""), "guard-hook", 5, "failed");
    assert!(report.strings("lines").contains(&format!("the repository's own hook {} was killed by signal 9",
        g.f.git.repo().join("own-hooks/post-commit").display())));
}

#[cfg(unix)]
fn refusal(case: &str) {
        let g = Guard::new();
        let config = g.f.common.join("wuji/guard.json");
        let pre_push = g.f.common.join("hooks/pre-push");
        if case == "foreign" { script(&pre_push, "exit 0"); }
        if case == "relative" {
            assert!(g.output(&["config", "core.hooksPath", "myhooks"]).status.success());
        }
        let before_config = fs::read(&config).unwrap();
        let before_hook = fs::read(&pre_push).unwrap();
        let folder = if case == "self" { ".git/hooks" } else { "own-hooks" };
        let report = check(g.ccwuji(&["--actor", "harness", "--json", "guard", "install", "--chain", folder]),
            "guard", 3, if case == "foreign" { "foreign-hook" } else { "refused" });
        match case {
            "foreign" => {
                assert!(report.strings("lines").contains(&format!(
                    "{} is a hook Wuji did not write; Wuji never overwrites one", pre_push.display())));
                assert!(report.strings("lines").contains(&"nothing was written".to_string()));
                assert_eq!(report.text("owner"), "the repository's own hooks");
                assert_eq!(report.text("next"), NEXT);
            }
            "relative" => {
                assert!(report.strings("lines").contains(&"core.hooksPath is \"myhooks\", not an absolute path: git \
                    resolves a relative hooks path in each folder, so one install cannot guard them all".to_string()));
                assert!(report.strings("lines").contains(&"nothing was written".to_string()));
                assert_eq!(report.text("owner"), "the repository's git config");
                assert_eq!(report.text("next"), "set core.hooksPath to an absolute folder, then ccwuji guard install \
                    --actor <name> --chain myhooks");
            }
            _ => {
                assert!(report.strings("lines").contains(&format!(
                    "the chain .git/hooks is the guard's hooks folder {}, so Wuji's hooks would run themselves",
                    g.f.common.join("hooks").display())));
                assert!(report.strings("lines").contains(&"nothing was written".to_string()));
                assert_eq!(report.text("owner"), "the repository's own hooks");
                assert_eq!(report.text("next"), NEXT);
            }
        }
        assert_eq!(fs::read(&config).unwrap(), before_config, "{case}");
        assert_eq!(fs::read(&pre_push).unwrap(), before_hook, "{case}");
        assert!(!g.f.git.repo().join("myhooks").exists(), "{case}");
}

#[cfg(unix)]
#[test]
fn foreign_hook_refuses_chain_install() { refusal("foreign"); }

#[cfg(unix)]
#[test]
fn relative_hooks_path_refuses_chain_install() { refusal("relative"); }

#[cfg(unix)]
#[test]
fn hooks_folder_refuses_itself_as_chain() { refusal("self"); }
