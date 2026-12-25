// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::{partner_side, Joining, PartnerName};
use git_memory::GitMemory;
use wuji_types::{GitError, JoinRunError};

#[test]
fn partner_side_names_a_missing_zone() {
    let git = GitMemory::new("repo");
    let zone_tip = commit(&git, &[], "base", &[]);
    let partner = PartnerName { zone: "a".into(), request: Some("r".into()) };
    let joining = Joining { zone: "b".into(), request: "s".into(), zone_tip };
    assert!(matches!(partner_side(&git, &partner, Some(&joining)),
        Err(JoinRunError::ZoneMissing(ref name)) if name == "refs/heads/zone/a"));
}

#[test]
fn partner_side_propagates_a_trailer_read_failure() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let zone = commit(&git, &[&base], "zone", &[]);
    let request = commit(&git, &[&base], "request", &[]);
    set_ref(&git, "refs/heads/zone/a", &zone);
    set_ref(&git, "refs/heads/req/a/r", &request);
    let partner = PartnerName { zone: "a".into(), request: Some("r".into()) };
    let joining = Joining { zone: "b".into(), request: "s".into(), zone_tip: base };
    let failure = GitError::refusal(vec![], "trailers failed");
    git.fail_once("trailers", failure.clone());
    assert!(matches!(partner_side(&git, &partner, Some(&joining)),
        Err(JoinRunError::Git(ref error)) if error == &failure));
}
