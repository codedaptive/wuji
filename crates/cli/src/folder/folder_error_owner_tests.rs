// codechi:test rit
//! folder_error_owner: each folders refusal's owner, NotAFolder's by whether the verb acts on its own folder, and none
//! for the rest.

use std::path::PathBuf;

use folders::plan::BelowFloor;
use folders::{FolderError, SweepEstimate};

use super::folder_error_owner;

#[test]
fn a_refusal_names_its_owner() {
    let path = || PathBuf::from("/w/x");
    let rows = [
        (FolderError::ZoneBranchMissing { branch: "zone/cli".to_string() }, false, Some("the zone's coordinator")),
        (FolderError::ZoneFolder { path: path(), zone: "cli".to_string() }, false, Some("the zone's coordinator")),
        (
            FolderError::NotAFolder { path: path(), reason: "a file is there".to_string() },
            false,
            Some("whoever put /w/x there"),
        ),
        (
            FolderError::NotAFolder { path: path(), reason: "its HEAD names no branch".to_string() },
            true,
            Some("this request"),
        ),
        (
            FolderError::BelowFloor(BelowFloor { free: 1, floor: 2, sweep: SweepEstimate { bytes: 0, reason: None } }),
            false,
            Some("whoever runs this machine"),
        ),
        (
            FolderError::BranchCheckedOut { branch: "req/cli/a".to_string(), path: path() },
            false,
            Some("the agent working in /w/x"),
        ),
        (
            FolderError::NotJoined {
                path: path(),
                branch: "refs/heads/req/cli/a".to_string(),
                zone_branch: "refs/heads/zone/cli".to_string(),
            },
            true,
            Some("this request"),
        ),
        (FolderError::BranchExists { branch: "req/cli/a".to_string() }, false, None),
    ];
    for (error, own_folder, owner) in rows {
        assert_eq!(folder_error_owner(&error, own_folder).as_deref(), owner, "{error:?} own_folder {own_folder}");
    }
}
