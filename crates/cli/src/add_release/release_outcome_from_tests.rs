// codechi:test zut

use wuji_types::Oid;
use land::{LineVersion, PolicyRefusal, ReleaseStore};

use super::{release_outcome_from, ReleaseOutcome};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn text(word: &str) -> String {
    word.to_string()
}

#[test]
fn release_outcome_from_maps_each_land_outcome_to_its_cli_outcome() {
    let rows: Vec<(land::ReleaseOutcome, ReleaseOutcome)> = vec![
        (land::ReleaseOutcome::Opened, ReleaseOutcome::Opened),
        (land::ReleaseOutcome::AlreadyOpen, ReleaseOutcome::AlreadyOpen),
        (land::ReleaseOutcome::DryRun, ReleaseOutcome::DryRun),
        (
            land::ReleaseOutcome::Policy(PolicyRefusal::NoPolicy { branch: text("main"), commit: oid(A) }),
            ReleaseOutcome::NoReleasePolicy,
        ),
        (
            land::ReleaseOutcome::Policy(PolicyRefusal::BadPolicy { key: text("version"), rule: text("is 1") }),
            ReleaseOutcome::BadReleasePolicy,
        ),
        (
            land::ReleaseOutcome::NoVersion { looked_for: text("a tag"), base: text("develop"), base_id: oid(A) },
            ReleaseOutcome::NoVersion,
        ),
        (
            land::ReleaseOutcome::NoTagForVersion { version: LineVersion { major: 3, minor: 2 } },
            ReleaseOutcome::NoTagForVersion,
        ),
        (land::ReleaseOutcome::UnknownRole { role: text("hotfix") }, ReleaseOutcome::Usage),
        (land::ReleaseOutcome::UnknownRevision { rev: text("nosuch") }, ReleaseOutcome::Refused),
        (land::ReleaseOutcome::RefMissing { refname: text("refs/heads/main") }, ReleaseOutcome::Refused),
        (
            land::ReleaseOutcome::PinConflict { branch: text("develop-1.3.x"), pinned: oid(A), found: oid(B) },
            ReleaseOutcome::PinConflict,
        ),
        (
            land::ReleaseOutcome::CopyConflict {
                store: ReleaseStore::Local,
                branch: text("develop-1.3.x"),
                planned: oid(A),
                found: oid(B),
            },
            ReleaseOutcome::CopyConflict,
        ),
        (land::ReleaseOutcome::LinePartlyOpen, ReleaseOutcome::LinePartlyOpen),
        (
            land::ReleaseOutcome::KeptChanging { branches: vec![text("refs/heads/develop-1.3.x")] },
            ReleaseOutcome::KeptChanging,
        ),
        (
            land::ReleaseOutcome::PolicyChanged {
                planned_commit: oid(A),
                planned_remotes: vec![text("origin")],
                commit: oid(B),
                remotes: vec![text("mirror")],
            },
            ReleaseOutcome::PolicyChanged,
        ),
        (
            land::ReleaseOutcome::PushRefused {
                remote: text("origin"),
                refname: text("refs/heads/develop-1.3.x"),
                reason: text("hook"),
            },
            ReleaseOutcome::PushRefused,
        ),
        (land::ReleaseOutcome::RemoteUnreachable { remote: text("origin") }, ReleaseOutcome::RemoteUnreachable),
        (
            land::ReleaseOutcome::PushFailed { remote: text("origin"), git_line: text("fatal") },
            ReleaseOutcome::PushFailed,
        ),
    ];
    for (outcome, expected) in rows {
        assert_eq!(release_outcome_from(&outcome), expected, "{expected:?}");
    }
}
