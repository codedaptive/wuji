// codechi:test rit
use std::{collections::HashSet, ffi::OsString};
use testkit::{raw_git, RawGitOpts};
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;
use crate::{json, support::{fixture_partners::Partners, oid, raw, REQUEST}};

#[test]
fn partner_pin_unknown_abbrev_refused() {
    let f = Partners::new();
    let prefix = "deadbeef";
    assert_eq!(f.git.rev_parse(prefix).unwrap(), None);
    let report = json::check(f.cut(&["--with", &format!("web@{prefix}")]), "folder", 3, "refused");
    assert!(report.lines().contains("nothing was made"), "{}", report.lines());
    assert!(!f.request.exists());
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), None);
}

#[test]
fn partner_pin_ambiguous_abbrev_refused() {
    let f = Partners::new();
    let env: Vec<(OsString, OsString)> = [
        ("GIT_AUTHOR_NAME", "Harness"), ("GIT_AUTHOR_EMAIL", "harness@example.com"), ("GIT_AUTHOR_DATE", "1700000000 +0000"),
        ("GIT_COMMITTER_NAME", "Harness"), ("GIT_COMMITTER_EMAIL", "harness@example.com"), ("GIT_COMMITTER_DATE", "1700000000 +0000"),
    ].into_iter().map(|(name, value)| (name.into(), value.into())).collect();
    let tree = oid(&raw(&f.git, &["rev-parse", &format!("{}^{{tree}}", f.web)]));
    let mut seen = HashSet::from([f.web.as_str()[..4].to_string()]);
    let mut tip = f.web.clone();
    let prefix = (0..2000).find_map(|n| {
        let opts = RawGitOpts { stdin: Some(format!("chain {n}\n").into_bytes()), env: env.clone(), ..Default::default() };
        tip = oid(&raw_git(f.git.repo(), &["commit-tree", tree.as_str(), "-p", tip.as_str()], &opts).stdout);
        let key = tip.as_str()[..4].to_string();
        (!seen.insert(key.clone())).then_some(key)
    }).expect("no two commits shared their first 4 hex digits within 2000 commits");
    raw(&f.git, &["update-ref", "refs/heads/zone/web", tip.as_str()]);
    json::check(f.cut(&["--with", &format!("web@{prefix}")]), "folder", 3, "refused");
    assert!(!f.request.exists());
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), None);
}

#[test]
fn partner_pin_known_abbrev_made() {
    let rows: [(&str, fn(&str) -> String); 2] = [("lower", str::to_lowercase), ("upper", str::to_uppercase)];
    for (name, case) in rows {
        let f = Partners::new();
        let pin = format!("web@{}", case(&f.web.as_str()[..8]));
        json::check(f.cut(&["--with", &pin]), "folder", 0, "made");
        let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
        assert_eq!(record.partners.len(), 1, "{name}");
        assert_eq!(record.partners[0].tip, f.web, "{name}");
        assert_eq!(record.partners[0].tip.as_str().len(), 40, "{name}");
    }
}
