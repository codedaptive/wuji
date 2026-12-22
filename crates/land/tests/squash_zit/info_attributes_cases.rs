// codechi:test rit
//! Repository info/attributes enables union merges for squash and would_merge_settling;
//! without it, both report the conflicted file.

use crate::fixture::{made, Fixture, SQUASH_REF, ZONE};
use land::{SquashAnswer, WouldMerge};
use std::path::PathBuf;

fn branches(fx: &Fixture, origin_has_change: bool) {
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

#[test]
fn info_attributes_union_makes_squash_and_would_merge_yes() {
    let fx = Fixture::new();
    branches(&fx, true);
    let info = fx.repo.path.join(".git/info");
    std::fs::create_dir_all(&info).unwrap();
    std::fs::write(info.join("attributes"), "CHANGELOG.md merge=union\n").unwrap();

    let squash = made(fx.squash(ZONE, None).unwrap());
    assert_eq!(fx.raw(&["show", &format!("{}:CHANGELOG.md", squash.commit)]), "base\norigin\nzone\n");
    assert_eq!(fx.merges(&squash).unwrap(), WouldMerge::Yes);
}

#[test]
fn info_attributes_absent_reports_conflicts() {
    let fx = Fixture::new();
    // No attributes file may set union for CHANGELOG.md: this control needs none. make exports GIT_ATTR_NOSYSTEM=1,
    // which turns the system attributes file off, but git still reads core.attributesFile's default in the user's
    // home ($XDG_CONFIG_HOME/git/attributes), so the repository's own config points it at /dev/null.
    fx.git(&["config", "core.attributesFile", "/dev/null"]);
    branches(&fx, true);
    let answer = fx.squash(ZONE, None).unwrap();
    assert_eq!(answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("CHANGELOG.md")] });
    assert_eq!(fx.ref_of(SQUASH_REF), None);

    let fx = Fixture::new();
    fx.git(&["config", "core.attributesFile", "/dev/null"]);
    branches(&fx, false);
    let squash = made(fx.squash(ZONE, None).unwrap());
    assert_eq!(
        fx.merges(&squash).unwrap(),
        WouldMerge::No { files: vec![PathBuf::from("CHANGELOG.md")] },
    );
}
