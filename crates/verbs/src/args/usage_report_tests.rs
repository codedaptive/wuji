// codechi:test zit
use super::{usage_report, UsageError};
use crate::report::{ExitCode, Report};

const INIT_USAGE: &str = "ccwuji init --actor <name> [--origin <branch>] [--integration <branch>] [--remote <name>] \
[--zone <zone>=[<path>[,<path>...]]]... [--root-file <path>]... [--build-dir <path>]... [--cap-bytes <n>] \
[--floor-bytes <n>] [--formatter <word>]... [--formatter-timeout <seconds>] [--require-land <name>[|<name>...]]... \
[--require-publish <name>[|<name>...]]... [--require-hotfix <name>[|<name>...]]... [--require-none] \
[--save-refuse <pattern>]... [--save-refuse-none] [--receipts <pattern>]... [--receipts-none] [--moot | --moot-off] [--checkpoint-remote <name>] \
[--replace] [--json]";

#[test]
fn an_unknown_verb_lists_the_verbs() {
    let error = UsageError { verb: Some("jump".to_string()), reason: "unknown verb \"jump\"".to_string(), json: true };
    assert_eq!(
        usage_report(&error),
        Report {
            verb: "jump".to_string(),
            exit: ExitCode::Usage,
            outcome: "usage".to_string(),
            lines: vec!["unknown verb \"jump\"".to_string(), "verbs: absorb, add-release, after-publish, back-out, backup, bisect, commit-files, disk, evidence, folder, guard, guard-hook, help, init, install, join, land, log, need, overlap, promote, publish, publish-hotfix, push, releases, rereview, resolve, restore, restore-backup, save, save-push, snapshot, squash, stats, status, sweep, undo, uninit, uninstall, withdraw, would-merge, zone".to_string()],
            owner: None,
            next: "ccwuji <verb>, one of: absorb, add-release, after-publish, back-out, backup, bisect, commit-files, disk, evidence, folder, guard, guard-hook, help, init, install, join, land, log, need, overlap, promote, publish, publish-hotfix, push, releases, rereview, resolve, restore, restore-backup, save, save-push, snapshot, squash, stats, status, sweep, undo, uninit, uninstall, withdraw, would-merge, zone".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn no_verb_has_an_empty_verb() {
    let report = usage_report(&UsageError { verb: None, reason: "no verb given".to_string(), json: false });
    assert_eq!(report.verb, "");
    assert_eq!(report.lines, vec!["no verb given".to_string(), "verbs: absorb, add-release, after-publish, back-out, backup, bisect, commit-files, disk, evidence, folder, guard, guard-hook, help, init, install, join, land, log, need, overlap, promote, publish, publish-hotfix, push, releases, rereview, resolve, restore, restore-backup, save, save-push, snapshot, squash, stats, status, sweep, undo, uninit, uninstall, withdraw, would-merge, zone".to_string()]);
    assert_eq!(report.next, "ccwuji <verb>, one of: absorb, add-release, after-publish, back-out, backup, bisect, commit-files, disk, evidence, folder, guard, guard-hook, help, init, install, join, land, log, need, overlap, promote, publish, publish-hotfix, push, releases, rereview, resolve, restore, restore-backup, save, save-push, snapshot, squash, stats, status, sweep, undo, uninit, uninstall, withdraw, would-merge, zone");
}

#[test]
fn a_known_verb_gives_its_usage_as_next() {
    let error = UsageError { verb: Some("init".to_string()), reason: "--key needs a value".to_string(), json: false };
    let report = usage_report(&error);
    assert_eq!(report.verb, "init");
    assert_eq!(report.exit as i32, 2);
    assert_eq!(report.next, INIT_USAGE);
}
