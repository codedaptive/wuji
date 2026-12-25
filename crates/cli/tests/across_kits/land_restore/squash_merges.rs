// codechi:test rit
use super::squash_world::{made, Fixture, SQUASH_REF, ZONE};
use std::collections::BTreeSet;
use std::path::PathBuf;
use wuji_types::{Squash, SquashAnswer, WouldMerge, WouldMergeWith};

fn changelog_branches(fx: &Fixture, origin_has_change: bool) {
    let base = fx.commit_on(&fx.base, &[("CHANGELOG.md", "base\n")], "add changelog", None);
    if origin_has_change {
        let origin = fx.commit_on(&base, &[("CHANGELOG.md", "base\norigin\n")], "origin", None);
        fx.set_branch("main", &origin);
    } else {
        fx.set_branch("main", &base);
    }
    let zone = fx.commit_on(&base, &[("CHANGELOG.md", "base\nzone\n")], "zone", Some("r1"));
    fx.set_branch("zone/land", &zone);
    let integration = fx.commit_on(&base, &[("CHANGELOG.md", "base\nintegration\n")], "integration", None);
    fx.set_branch("integration", &integration);
}

fn two_squashes(fx: &Fixture) -> (Squash, Squash) {
    let first = fx.commit_on(&fx.base, &[("f", "first\n")], "first", Some("r1"));
    fx.set_branch("zone/land", &first);
    let first = made(fx.squash(ZONE, None).unwrap());

    let second = fx.commit_on(&fx.base, &[("other", "second\n")], "second", Some("r2"));
    fx.set_branch("zone/join", &second);
    let second = made(fx.squash("join", None).unwrap());
    (first, second)
}

fn reachable_objects(fx: &Fixture) -> BTreeSet<String> {
    fx.raw(&["rev-list", "--objects", "--all"]).lines().map(str::to_owned).collect()
}

#[test]
fn info_attributes_union_makes_squash_and_would_merge_yes() {
    let fx = Fixture::new();
    changelog_branches(&fx, true);
    let info = fx.common().join("info");
    std::fs::create_dir_all(&info).unwrap();
    std::fs::write(info.join("attributes"), "CHANGELOG.md merge=union\n").unwrap();

    let squash = made(fx.squash(ZONE, None).unwrap());
    assert_eq!(fx.raw(&["show", &format!("{}:CHANGELOG.md", squash.commit)]), "base\norigin\nzone\n");
    assert_eq!(fx.merges(&squash).unwrap(), WouldMerge::Yes);
}

#[test]
fn info_attributes_absent_reports_conflicts() {
    let fx = Fixture::new();
    fx.git(&["config", "core.attributesFile", "/dev/null"]);
    changelog_branches(&fx, true);
    let answer = fx.squash(ZONE, None).unwrap();
    assert_eq!(answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("CHANGELOG.md")] });
    assert_eq!(fx.ref_of(SQUASH_REF), None);

    let fx = Fixture::new();
    fx.git(&["config", "core.attributesFile", "/dev/null"]);
    changelog_branches(&fx, false);
    let squash = made(fx.squash(ZONE, None).unwrap());
    assert_eq!(fx.merges(&squash).unwrap(), WouldMerge::No { files: vec![PathBuf::from("CHANGELOG.md")] });
}

#[test]
fn a_conflict_lists_the_files_and_moves_nothing() {
    let fx = Fixture::new();
    let o = fx.commit_on(&fx.base, &[("f", "origin\n")], "origin f", None);
    fx.set_branch("main", &o);
    let z = fx.commit_on(&fx.base, &[("f", "zone\n")], "zone f", Some("r1"));
    fx.set_branch("zone/land", &z);
    let before = fx.observe();

    let answer = fx.squash(ZONE, None).unwrap();

    assert_eq!(answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("f")] });
    assert_eq!(fx.ref_of(SQUASH_REF), None);
    assert_eq!(fx.ref_of("refs/heads/zone/land"), Some(z));
    assert_eq!(fx.ref_of("refs/heads/main"), Some(o));
    assert_eq!(fx.observe(), before);
}

#[test]
fn preview_leaves_refs_and_reachable_objects_unchanged() {
    let fx = Fixture::new();
    let (first, second) = two_squashes(&fx);
    let (refs_before, _) = fx.observe();
    let objects_before = reachable_objects(&fx);

    assert_eq!(fx.merges_with(&first, &[second]).unwrap(), WouldMergeWith::Clean);

    assert_eq!(fx.observe().0, refs_before);
    assert_eq!(reachable_objects(&fx), objects_before);
    assert_eq!(fx.ref_of("refs/heads/integration"), Some(fx.base.clone()));
}
