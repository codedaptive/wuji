// codechi:test zut

use wuji_types::Oid;
use land::{LineVersion, PolicyRefusal, ReleaseOutcome, ReleaseStore};

use super::release_said;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddddddddddd";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn release_said_names_what_land_named_for_each_outcome() {
    let rows: Vec<(&str, ReleaseOutcome, Option<&str>)> = vec![
        ("opened", ReleaseOutcome::Opened, None),
        ("already open", ReleaseOutcome::AlreadyOpen, None),
        ("dry run", ReleaseOutcome::DryRun, None),
        (
            "no policy",
            ReleaseOutcome::Policy(PolicyRefusal::NoPolicy { branch: "main".to_string(), commit: oid(D) }),
            Some(
                "this repository has no .wuji/release.toml at main (dddddddddddddddddddddddddddddddddddddddd), so \
                 add-release has no line names or remotes; nothing ran",
            ),
        ),
        (
            "bad policy",
            ReleaseOutcome::Policy(PolicyRefusal::BadPolicy {
                key: "line.base".to_string(),
                rule: "line.base is a branch name".to_string(),
            }),
            Some(".wuji/release.toml breaks a rule at line.base: line.base is a branch name"),
        ),
        (
            "no version",
            ReleaseOutcome::NoVersion {
                looked_for: "a tag matching v{major}.{minor}.{patch}".to_string(),
                base: "develop".to_string(),
                base_id: oid(A),
            },
            Some(
                "no current version: looked for a tag matching v{major}.{minor}.{patch} at develop \
                 (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)",
            ),
        ),
        (
            "no tag for version",
            ReleaseOutcome::NoTagForVersion { version: LineVersion { major: 3, minor: 2 } },
            Some("no v3.2.* tag and no branch of the 3.2 line in any store"),
        ),
        (
            "unknown role",
            ReleaseOutcome::UnknownRole { role: "hotfix".to_string() },
            Some("the policy names no role hotfix"),
        ),
        (
            "unknown revision",
            ReleaseOutcome::UnknownRevision { rev: "nosuch".to_string() },
            Some("\"nosuch\" names no commit in this repository; nothing was read or written"),
        ),
        (
            "missing origin",
            ReleaseOutcome::RefMissing { refname: "refs/heads/main".to_string() },
            Some("refs/heads/main does not exist; nothing was read or written"),
        ),
        (
            "missing base",
            ReleaseOutcome::RefMissing { refname: "refs/heads/develop".to_string() },
            Some("refs/heads/develop does not exist; no line branch was read and nothing was written"),
        ),
        (
            "pin conflict",
            ReleaseOutcome::PinConflict { branch: "candidate-1.3.x".to_string(), pinned: oid(B), found: oid(C) },
            Some(
                "candidate-1.3.x on the line record is at cccccccccccccccccccccccccccccccccccccccc, which does not \
                 contain the pinned bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            ),
        ),
        (
            "copy conflict in the local store",
            ReleaseOutcome::CopyConflict {
                store: ReleaseStore::Local,
                branch: "develop-1.3.x".to_string(),
                planned: oid(A),
                found: oid(C),
            },
            Some(
                "develop-1.3.x in local is at cccccccccccccccccccccccccccccccccccccccc, which diverges from the \
                 planned aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
        ),
        (
            "copy conflict on a remote names the remote",
            ReleaseOutcome::CopyConflict {
                store: ReleaseStore::Remote("mirror".to_string()),
                branch: "develop-1.3.x".to_string(),
                planned: oid(A),
                found: oid(C),
            },
            Some(
                "develop-1.3.x in mirror is at cccccccccccccccccccccccccccccccccccccccc, which diverges from the \
                 planned aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
        ),
        ("line partly open", ReleaseOutcome::LinePartlyOpen, Some("the line is partly open")),
        (
            "kept changing",
            ReleaseOutcome::KeptChanging {
                branches: names(&["refs/heads/develop-1.3.x", "refs/heads/candidate-1.3.x"]),
            },
            Some("refs/heads/develop-1.3.x, refs/heads/candidate-1.3.x kept changing for three rounds"),
        ),
        (
            "policy changed",
            ReleaseOutcome::PolicyChanged {
                planned_commit: oid(D),
                planned_remotes: names(&["origin"]),
                commit: oid(E),
                remotes: names(&["origin", "mirror"]),
            },
            Some(
                "this version's unfinished plan used the policy at dddddddddddddddddddddddddddddddddddddddd with \
                 remotes origin; the policy is now eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee with remotes origin, \
                 mirror",
            ),
        ),
        (
            "push refused names the remote and the ref; git's words are the reason, not said",
            ReleaseOutcome::PushRefused {
                remote: "origin".to_string(),
                refname: "refs/heads/candidate-1.3.x".to_string(),
                reason: "pre-receive hook declined".to_string(),
            },
            Some("origin refused refs/heads/candidate-1.3.x"),
        ),
        (
            "remote unreachable",
            ReleaseOutcome::RemoteUnreachable { remote: "mirror".to_string() },
            Some("mirror could not be read"),
        ),
        (
            "push failed names no cause; git's line is the reason, not said",
            ReleaseOutcome::PushFailed {
                remote: "origin".to_string(),
                git_line: "fatal: the remote end hung up unexpectedly".to_string(),
            },
            Some("the push to origin failed; what origin holds now is listed above"),
        ),
    ];
    for (case, outcome, expected) in rows {
        assert_eq!(release_said(&outcome, "main").as_deref(), expected, "{case}");
    }
}
