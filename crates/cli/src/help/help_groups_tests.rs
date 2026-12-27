// codechi:test zut
use super::{HelpEntry, HELP_GROUPS};
use verbs::args::VERBS;

fn entry(name: &str) -> &'static HelpEntry {
    HELP_GROUPS
        .iter()
        .flat_map(|group| group.entries.iter())
        .find(|entry| entry.name == name)
        .expect("the name is in the help")
}

#[test]
fn the_groups_are_agent_folder_landing_setup_with_the_spec_headings() {
    let groups: Vec<(&str, &str)> = HELP_GROUPS.iter().map(|group| (group.key, group.heading)).collect();
    assert_eq!(
        groups,
        vec![
            ("agent", "Folder verbs (run in your folder)"),
            ("folder", "Making folders, publishing and upkeep"),
            ("landing", "Zone and landing verbs (they leave once every caller has cut over; SPEC-separation)"),
            ("setup", "Setup"),
        ]
    );
}

#[test]
fn folder_is_listed_three_times_and_every_other_name_once() {
    let mut listed: Vec<&str> =
        HELP_GROUPS.iter().flat_map(|group| group.entries.iter()).map(|entry| entry.name).collect();
    listed.sort_unstable();
    let mut expected: Vec<&str> = VERBS.iter().map(|verb| verb.name).collect();
    expected.extend(["folder", "folder", "help operator", "help landing", "--version"]);
    expected.sort_unstable();
    assert_eq!(listed, expected);
}

#[test]
fn each_group_lists_its_verbs_in_the_spec_order() {
    let names: Vec<Vec<&str>> =
        HELP_GROUPS.iter().map(|group| group.entries.iter().map(|entry| entry.name).collect()).collect();
    assert_eq!(
        names,
        vec![
            vec!["status", "save", "save-push", "join", "resolve", "need", "undo", "absorb"],
            vec![
                "init",
                "folder",
                "push",
                "folder",
                "snapshot",
                "disk",
                "sweep",
                "log",
                "restore",
                "guard",
                "guard-hook",
                "backup",
                "restore-backup",
                "add-release",
                "releases",
                "stats",
            ],
            vec![
                "zone",
                "folder",
                "overlap",
                "squash",
                "withdraw",
                "would-merge",
                "rereview",
                "land",
                "commit-files",
                "back-out",
                "publish",
                "publish-hotfix",
                "evidence",
                "after-publish",
                "promote",
                "bisect",
            ],
            vec!["install", "uninstall", "uninit", "help", "help operator", "help landing", "--version"],
        ]
    );
}

#[test]
fn zone_has_the_spec_line() {
    assert_eq!(
        entry("zone"),
        &HelpEntry {
            name: "zone",
            term: "zone set <zone>=<path>[,<path>...]",
            line: "set one zone's paths, and the root files with --root-file, keeping the rest of the config",
        }
    );
}

#[test]
fn status_has_the_spec_line() {
    assert_eq!(
        entry("status"),
        &HelpEntry {
            name: "status",
            term: "status",
            line: "where you are: your branch, its parent, what you changed, whether the parent moved, anything conflicted, and the next step",
        }
    );
}

#[test]
fn the_three_folder_rows_have_the_spec_words_in_their_groups() {
    let rows: Vec<(&str, &str, &str)> = HELP_GROUPS
        .iter()
        .flat_map(|group| group.entries.iter().map(move |entry| (group.key, entry)))
        .filter(|(_, entry)| entry.name == "folder")
        .map(|(key, entry)| (key, entry.term, entry.line))
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                "folder",
                "folder new <path> --parent <branch> --branch <branch> --paths <path>...",
                "make a sparse checkout on a new branch from its parent",
            ),
            (
                "folder",
                "folder remove|widen|narrow",
                "remove a folder; widen a folder for one run, then narrow it back to its recorded paths",
            ),
            (
                "landing",
                "folder zone|restart|request|attempts|keep|drop|refresh|release",
                "make and refresh zone, request and attempt folders; keep or drop attempts; release a request from its partners",
            ),
        ]
    );
}

#[test]
fn push_has_the_branch_term_and_lease_line() {
    assert_eq!(
        entry("push"),
        &HelpEntry {
            name: "push",
            term: "push <branch> [--remote <name>]",
            line: "push a branch forward to a remote under a lease and check it is there",
        }
    );
}

#[test]
fn guard_has_the_spec_line() {
    assert_eq!(
        entry("guard"),
        &HelpEntry {
            name: "guard",
            term: "guard install|status",
            line: "the git hooks that let only Wuji's own operations move the guarded branches; install's --protect <branch> lists a protected branch",
        }
    );
}

#[test]
fn guard_hook_is_run_by_git() {
    assert_eq!(
        entry("guard-hook"),
        &HelpEntry {
            name: "guard-hook",
            term: "guard-hook <name>",
            line: "run by git's hooks, not by hand; a refusal is exit 3, and git stops the push or the ref update it was preparing",
        }
    );
}

#[test]
fn land_has_the_resolution_term_and_the_spec_line_without_the_citation() {
    assert_eq!(
        entry("land"),
        &HelpEntry {
            name: "land",
            term: "land <commit> [--resolution <commit>]",
            line: "land a squash on integration; with --resolution, a conflicting one on a commit that resolves only its conflicted files",
        }
    );
}

#[test]
fn version_has_the_spec_line_without_the_citation() {
    assert_eq!(
        entry("--version"),
        &HelpEntry { name: "--version", term: "--version", line: "the version and the commit" }
    );
}

#[test]
fn join_and_the_two_flow_rows_have_the_spec_lines() {
    for (name, term, line) in [
        ("join", "join", "join your work into its parent branch; rebased if the parent moved"),
        ("help operator", "help operator", "the operator's flow: checkouts, joins, publishing and recovery"),
        ("help landing", "help landing", "the zone and landing flow, until it leaves"),
    ] {
        assert_eq!((entry(name).term, entry(name).line), (term, line), "{name}");
    }
}

#[test]
fn shared_rows_share_term_and_line() {
    for (first, second, term, line) in [
        (
            "install",
            "uninstall",
            "install, uninstall",
            "place ccwuji and offer skill wiring; remove what install placed",
        ),
        ("backup", "restore-backup", "backup, restore-backup <host>", "make a backup; restore from one"),
    ] {
        for name in [first, second] {
            assert_eq!((entry(name).term, entry(name).line), (term, line), "{name}");
        }
    }
}

#[test]
fn add_release_and_releases_have_the_spec_lines_with_the_citation() {
    assert_eq!(
        entry("add-release"),
        &HelpEntry {
            name: "add-release",
            term: "add-release (--feature|--major|--version <X.Y>) [--from ...]... [--policy-at <commit>] [--dry-run]",
            line: "open a release line's branches from .wuji/release.toml, locally and on its remotes; it never moves an existing branch (ADR 0131)",
        }
    );
    assert_eq!(
        entry("releases"),
        &HelpEntry {
            name: "releases",
            term: "releases",
            line: "list the release lines found, locally and on the policy's remotes (ADR 0131)",
        }
    );
}
