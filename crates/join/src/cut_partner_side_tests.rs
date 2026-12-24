// codechi:test zut
use super::replay_commit_tests::commit;
use crate::{cut_partner_side, JoinRunError, PartnerName, PartnerSide};
use git_memory::GitMemory;
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid, RefUpdate};

#[test]
fn cut_partner_side_answers_none_for_invalid_and_unknown_pins() {
    let unknown = "3".repeat(64);
    let mut failures = Vec::new();
    for (label, pin, method) in [
        ("ref name / read_ref", Some("refs/heads/zone/a"), Some("read_ref")),
        ("ref name / rev_parse", Some("refs/heads/zone/a"), Some("rev_parse")),
        ("HEAD / read_ref", Some("HEAD"), Some("read_ref")),
        ("HEAD / rev_parse", Some("HEAD"), Some("rev_parse")),
        ("abbreviation / read_ref", None, Some("read_ref")),
        ("abbreviation / rev_parse", None, Some("rev_parse")),
        ("unknown 64-hex", Some(unknown.as_str()), None),
    ] {
        let git = GitMemory::new("repo");
        let tip = commit(&git, &[], "tip", &[]);
        set_ref(&git, "refs/heads/zone/a", &tip);
        let name = PartnerName { zone: "a".into(), request: None };
        if let Some(method) = method {
            git.fail_once(method, GitError::refusal(vec![], "unexpected git call"));
        }
        let result = cut_partner_side(&git, &name, Some(pin.unwrap_or(&tip.as_str()[..7])));
        if !matches!(result, Ok(None)) {
            failures.push(format!("{label}: expected Ok(None), got {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn cut_partner_side_names_an_unpinned_missing_zone() {
    let git = GitMemory::new("repo");
    let name = PartnerName { zone: "a".into(), request: None };
    assert!(matches!(cut_partner_side(&git, &name, None),
        Err(JoinRunError::ZoneMissing(ref name)) if name == "refs/heads/zone/a"));
}

#[test]
fn cut_partner_side_propagates_a_request_ref_listing_failure() {
    let git = GitMemory::new("repo");
    let tip = commit(&git, &[], "tip", &[]);
    let name = PartnerName { zone: "a".into(), request: None };
    let failure = GitError::refusal(vec![], "list failed");
    git.fail_once("list_refs", failure.clone());
    assert!(matches!(cut_partner_side(&git, &name, Some(tip.as_str())),
        Err(JoinRunError::Git(ref error)) if error == &failure));
}

pub(super) fn set_ref(git: &GitMemory, name: &str, tip: &Oid) {
    let update = RefUpdate { refname: name.into(), old: None, new: tip.clone() };
    git.update_refs(&[update]).unwrap();
}

#[test]
fn named_side_never_follows_the_zone_past_the_request() {
    let git = GitMemory::new("repo");
    let req = commit(&git, &[], "request", &[]);
    let zone = commit(&git, &[&req], "zone", &[]);
    set_ref(&git, "refs/heads/zone/a", &zone);
    set_ref(&git, "refs/heads/req/a/r", &req);
    let name = PartnerName { zone: "a".into(), request: Some("r".into()) };
    assert_eq!(cut_partner_side(&git, &name, None).unwrap(), Some(PartnerSide { tip: req, as_zone: None }));
}

#[test]
fn pin_must_be_a_commit_on_an_exact_zone_or_request_branch() {
    let name = PartnerName { zone: "a".into(), request: None };
    for (branch, accepted) in [
        ("zone/a", true), ("req/a/r", true), ("req/aa/r", false),
        ("zone/b", false), ("req/a/r/extra", false), ("try/a/r", false),
    ] {
        let git = GitMemory::new("repo");
        let pin = commit(&git, &[], "pin", &[]);
        let tip = commit(&git, &[&pin], "tip", &[]);
        set_ref(&git, &format!("refs/heads/{branch}"), &tip);
        let side = cut_partner_side(&git, &name, Some(pin.as_str())).unwrap();
        assert_eq!(side.map(|s| s.tip), accepted.then_some(pin), "{branch}");
    }
    let git = GitMemory::new("repo");
    assert_eq!(cut_partner_side(&git, &name, Some(&"3".repeat(40))).unwrap(), None);
}
