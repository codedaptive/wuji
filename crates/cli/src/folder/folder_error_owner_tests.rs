// codechi:test rit
use std::path::PathBuf;

use verbs::report::Holder;
use wuji_types::{BelowFloor, FolderError, SweepEstimate};

use super::folder_error_owner;

#[test]
fn a_refusal_names_its_owner() {
    let path = || PathBuf::from("/w/x");
    let off_branch = || FolderError::NotAFolder { path: path(), reason: "its HEAD names no branch".to_string() };
    let not_joined = || FolderError::NotJoined {
        path: path(),
        branch: "refs/heads/req/cli/a".to_string(),
        zone_branch: "refs/heads/zone/cli".to_string(),
    };
    let (request, checkout) = (Holder::Request, Holder::Checkout);
    let rows = [
        (
            FolderError::ZoneBranchMissing { branch: "zone/cli".to_string() },
            false,
            request,
            Some("the zone's coordinator"),
        ),
        (
            FolderError::ZoneFolder { path: path(), zone: "cli".to_string() },
            false,
            request,
            Some("the zone's coordinator"),
        ),
        (
            FolderError::NotAFolder { path: path(), reason: "a file is there".to_string() },
            false,
            request,
            Some("whoever put /w/x there"),
        ),
        (off_branch(), true, request, Some("this request")),
        (off_branch(), true, checkout, Some("this checkout")),
        (
            FolderError::BelowFloor(BelowFloor { free: 1, floor: 2, sweep: SweepEstimate { bytes: 0, reason: None } }),
            false,
            request,
            Some("whoever runs this machine"),
        ),
        (
            FolderError::BranchCheckedOut { branch: "req/cli/a".to_string(), path: path() },
            false,
            request,
            Some("the agent working in /w/x"),
        ),
        (not_joined(), true, request, Some("this request")),
        (not_joined(), true, checkout, Some("this checkout")),
        (
            FolderError::NotOnParent {
                path: PathBuf::from("/w/fix"),
                branch: "refs/heads/feature/x".to_string(),
                parent: "refs/heads/topic/a".to_string(),
            },
            true,
            checkout,
            Some("this checkout"),
        ),
        (
            FolderError::NotOnParent {
                path: PathBuf::from("/w/fix"),
                branch: "refs/heads/feature/x".to_string(),
                parent: "refs/heads/topic/a".to_string(),
            },
            false,
            request,
            Some("this checkout"),
        ),
        (
            FolderError::PartlyRemoved { path: PathBuf::from("/wt/a"), left: vec![PathBuf::from(".git"), PathBuf::from("build")] },
            true, request, Some("whoever holds files in /wt/a open, or may delete them"),
        ),
        (
            FolderError::PartlyRemoved { path: PathBuf::from("/wt/a"), left: vec![PathBuf::from(".git"), PathBuf::from("build")] },
            false, request, Some("whoever holds files in /wt/a open, or may delete them"),
        ),
        (FolderError::BranchExists { branch: "req/cli/a".to_string() }, false, request, None),
    ];
    for (error, own_folder, holder, owner) in rows {
        assert_eq!(
            folder_error_owner(&error, own_folder, holder).as_deref(),
            owner,
            "{error:?} own_folder {own_folder} {holder:?}"
        );
    }
}
