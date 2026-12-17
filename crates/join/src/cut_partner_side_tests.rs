use super::*;
use crate::replay_git_fake::ReplayGitFake;

#[test]
fn named_side_never_follows_the_zone_past_the_request() {
    let mut git = ReplayGitFake::default();
    let zone = Oid::parse(&"1".repeat(40)).unwrap();
    let req = Oid::parse(&"2".repeat(40)).unwrap();
    git.refs.insert("refs/heads/zone/a".into(), zone.clone());
    git.refs.insert("refs/heads/req/a/r".into(), req.clone());
    git.ancestors.push((req.clone(), zone));
    let name = PartnerName {
        zone: "a".into(),
        request: Some("r".into()),
    };
    assert_eq!(
        cut_in(&git, &name, None).unwrap(),
        Some(PartnerSide {
            tip: req,
            as_zone: None
        })
    );
}

#[test]
fn pin_must_be_a_commit_on_an_exact_zone_or_request_branch() {
    let mut git = ReplayGitFake::default();
    let tip = Oid::parse(&"1".repeat(40)).unwrap();
    let pin = Oid::parse(&"2".repeat(40)).unwrap();
    let name = PartnerName {
        zone: "a".into(),
        request: None,
    };
    git.rev_parse = Some(Ok(Some(pin.clone())));
    git.ancestors.push((pin.clone(), tip.clone()));
    for (branch, accepted) in [
        ("zone/a", true),
        ("req/a/r", true),
        ("req/aa/r", false),
        ("zone/b", false),
        ("req/a/r/extra", false),
        ("try/a/r", false),
    ] {
        git.refs.clear();
        git.refs.insert(format!("refs/heads/{branch}"), tip.clone());
        let side = cut_in(&git, &name, Some("2222222")).unwrap();
        assert_eq!(side.map(|s| s.tip), accepted.then(|| pin.clone()), "{branch}");
    }
    git.rev_parse = Some(Ok(None));
    assert_eq!(cut_in(&git, &name, Some("3333333")).unwrap(), None);
}
