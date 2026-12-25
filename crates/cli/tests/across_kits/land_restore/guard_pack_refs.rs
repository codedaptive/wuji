// codechi:test rit
use super::guard_world::{no_signing, refs, GuardWorld};
use super::support::{commit, tree};
use crate::support::with_land_log;
use land::{read_guard_evidence, read_guard_packs, record_evidence};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use testkit::{raw_git, RawGitOpts};
use wuji_api::GitRefs;
use wuji_system::System;
use wuji_types::{guard_decide_with_packs, EvidenceRule, GuardHook, GuardVerdict};

const ZERO: &str = "0000000000000000000000000000000000000000";

#[test]
fn pack_refs_transactions_and_non_pack_moves() {
    let world = GuardWorld::new();
    let git = &world.git;
    let path = &world.repo.path;
    no_signing(path);
    let base = commit(path, &tree(path, b"base\n"), &[], "base\n");
    let child = commit(path, &tree(path, b"child\n"), std::slice::from_ref(&base), "child\n");
    for name in ["refs/heads/main", "refs/heads/integration"] {
        raw_git(path, &["update-ref", name, base.as_str()], &RawGitOpts::default());
    }
    with_land_log(git, |log| record_evidence(git, log, "approval", &base, "zit@host", "", None)).unwrap();
    let evidence_ref = format!("refs/wuji/evidence/{base}/approval");
    let evidence_oid = git.read_ref(&evidence_ref).unwrap().unwrap();
    let guarded = [
        ("refs/heads/main", &base),
        ("refs/heads/integration", &base),
        (evidence_ref.as_str(), &evidence_oid),
    ];
    let packed_path = path.join(".git/packed-refs");
    let before = if packed_path.exists() { fs::read_to_string(&packed_path).unwrap() } else { String::new() };
    for (name, _) in guarded {
        assert!(path.join(".git").join(name).is_file(), "{name} must be loose");
        assert!(!before.lines().any(|line| line.split_whitespace().nth(1) == Some(name)), "{name} is packed");
    }

    let hook_path = world.hooks.join("reference-transaction");
    fs::write(&hook_path, "#!/bin/sh\nexec >> .git/pack-hook-runs\nprintf '== %s\\n' \"$1\"\ncat\n").unwrap();
    fs::set_permissions(&hook_path, fs::Permissions::from_mode(0o755)).unwrap();
    raw_git(path, &["pack-refs", "--all"], &RawGitOpts::default());
    let recording = fs::read_to_string(path.join(".git/pack-hook-runs")).unwrap();
    let prepared: Vec<&str> = recording
        .split("== ")
        .filter_map(|run| run.strip_prefix("prepared\n"))
        .collect();
    let packed = fs::read_to_string(&packed_path).unwrap();
    for (name, oid) in guarded {
        for line in [format!("{ZERO} {oid} {name}"), format!("{oid} {ZERO} {name}")] {
            assert!(prepared.iter().any(|input| input.lines().any(|actual| actual == line)), "missing {line}");
        }
        assert_eq!(git.read_ref(name).unwrap().as_ref(), Some(oid), "{name}");
        assert!(packed.lines().any(|line| line == format!("{oid} {name}")), "{name} is not packed");
    }

    let hook = GuardHook::ReferenceTransaction { state: "prepared".into() };
    let refs = refs();
    let rule = EvidenceRule { land: vec![], publish: vec!["ccjin-proven".into()] };
    let mut failures = Vec::new();
    let mut check = |name: &str, input: &str, allow: bool| {
        let packs = read_guard_packs(git, &System, &hook, input, &refs, &[]).unwrap();
        let evidence = read_guard_evidence(git, &hook, input, &refs).unwrap();
        let got = guard_decide_with_packs(&hook, input, &refs, &[], None, Some(&rule), None, &evidence, &packs);
        let correct = matches!((&got, allow), (GuardVerdict::Allow, true) | (GuardVerdict::Refuse { .. }, false));
        if !correct {
            failures.push(format!("{name}: got {got:?}, expected {}", if allow { "Allow" } else { "Refuse" }));
        }
    };
    for (index, input) in prepared.iter().enumerate() {
        check(&format!("pack prepared {index}"), input, true);
    }

    raw_git(path, &["update-ref", "refs/heads/integration", child.as_str()], &RawGitOpts::default());
    let packed = fs::read_to_string(&packed_path).unwrap();
    assert!(packed.lines().any(|line| line == format!("{base} refs/heads/integration")));
    for (name, input) in [
        ("create does not resolve to new", format!("{ZERO} {child} refs/heads/main\n")),
        ("delete is not packed at old", format!("{child} {ZERO} refs/heads/integration\n")),
    ] {
        check(name, &input, false);
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
