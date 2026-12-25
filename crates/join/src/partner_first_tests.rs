// codechi:test zut
use super::replay_commit_tests::commit;
use crate::partner_first::partner_first;
use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_types::{JoinRunError, Oid, Partner, PartnerFiles};

#[test]
fn partner_first_rows() {
    let git = GitMemory::new("repo");
    let parent = commit(&git, &[], "zone", &[("a", "zone"), ("b", "zone"), ("shared", "zone")]);
    let one = commit(&git, &[&parent], "one", &[("a", "one"), ("b", "zone"), ("shared", "one")]);
    let two = commit(&git, &[&parent], "two", &[("a", "zone"), ("b", "two"), ("shared", "two")]);
    let idle = commit(&git, &[&parent], "idle", &[("a", "zone"), ("b", "zone"), ("shared", "zone"), ("other", "idle")]);
    let missing = Oid::parse(&"3".repeat(40)).unwrap();
    let partner = |zone: &str, request: Option<&str>, tip: &Oid| Partner {
        zone: zone.into(),
        request: request.map(Into::into),
        tip: tip.clone(),
    };
    let files = |zone: &str, request: Option<&str>, files: &[&str]| PartnerFiles {
        zone: zone.into(),
        request: request.map(Into::into),
        files: files.iter().map(PathBuf::from).collect(),
    };
    let mut failures = Vec::new();
    for (label, recorded, conflicted, expected) in [
        (
            "one partner, one conflicted file",
            vec![partner("web", Some("WO-web-1"), &one)],
            vec!["a"],
            Some(vec![files("web", Some("WO-web-1"), &["a"])]),
        ),
        (
            "two partners in record order, own and shared files",
            vec![partner("web", None, &two), partner("api", Some("WO-api-1"), &one)],
            vec!["shared", "b", "a"],
            Some(vec![files("web", None, &["shared", "b"]), files("api", Some("WO-api-1"), &["shared", "a"])]),
        ),
        (
            "a partner changing no conflicted file is left out",
            vec![partner("idle", None, &idle), partner("web", None, &one)],
            vec!["a"],
            Some(vec![files("web", None, &["a"])]),
        ),
        ("no partner changes a conflicted file", vec![partner("idle", None, &idle)], vec!["a", "b"], Some(vec![])),
        ("changed_files fails", vec![partner("web", None, &missing)], vec!["a"], None),
    ] {
        let conflicted: Vec<PathBuf> = conflicted.into_iter().map(PathBuf::from).collect();
        let result = partner_first(&git, &parent, &recorded, &conflicted);
        let passed = match (&result, &expected) {
            (Ok(found), Some(wanted)) => found == wanted,
            (Err(JoinRunError::Git(_)), None) => true,
            _ => false,
        };
        if !passed {
            failures.push(format!("{label}: expected {expected:?}, got {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
