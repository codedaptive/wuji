use crate::fixture::{made, oid, refs, Fixture, ACTOR, ZONE};
use join::Receipts;
use land::{squash_with_commit_hooks, squash_with_commit_hooks_settling, would_merge, would_merge_settling,
    would_merge_with, would_merge_with_settling, SquashAnswer, WouldMerge, WouldMergeWith};
use std::path::{Path, PathBuf};

#[test]
fn squash_settles_receipts_to_origin() {
    for also_conflict in [false, true] {
        let fx = Fixture::new();
        let base = fx.commit_on(&fx.base, &[("receipts.lock", "base\n")], "receipt base", None);
        let mut origin_files = vec![("receipts.lock", "origin\n")];
        let mut zone_files = vec![("receipts.lock", "zone\n")];
        if also_conflict {
            origin_files.push(("f", "origin\n"));
            zone_files.push(("f", "zone\n"));
        }
        let origin = fx.commit_on(&base, &origin_files, "origin", None);
        let zone = fx.commit_on(&base, &zone_files, "zone", Some("r1"));
        fx.set_branch("main", &origin);
        fx.set_branch("zone/land", &zone);
        if !also_conflict {
            assert_eq!(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, None).unwrap(),
                SquashAnswer::Conflicted { files: vec![PathBuf::from("receipts.lock")] });
        }
        let matcher = |p: &Path| p == Path::new("receipts.lock");
        let result =
            squash_with_commit_hooks_settling(&fx.land_git(), &refs(), ZONE, ACTOR, None, &Receipts(&matcher))
                .unwrap();
        assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
        if also_conflict {
            assert_eq!(result.answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("f")] });
        } else {
            let squash = made(result.answer);
            assert_eq!(fx.raw(&["show", &format!("{}:receipts.lock", squash.commit)]), "origin\n");
        }
    }
}

#[test]
fn would_merge_settles_receipts_to_integration() {
    let fx = Fixture::new();
    let base = fx.commit_on(&fx.base, &[("receipts.lock", "base\n")], "receipt base", None);
    fx.set_branch("main", &base);
    let integration = fx.commit_on(&base, &[("receipts.lock", "integration\n")], "integration", None);
    fx.set_branch("integration", &integration);
    let zone = fx.commit_on(&base, &[("receipts.lock", "zone\n")], "zone", Some("r1"));
    fx.set_branch("zone/land", &zone);
    let squash = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, None).unwrap());
    assert_eq!(would_merge(&fx.land_git(), &refs(), &squash).unwrap(),
        WouldMerge::No { files: vec![PathBuf::from("receipts.lock")] });
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result = would_merge_settling(&fx.land_git(), &refs(), &squash, &Receipts(&matcher)).unwrap();
    assert_eq!(result.answer, WouldMerge::Yes);
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    assert_eq!(fx.ref_of("refs/heads/integration"), Some(integration));
}

#[test]
fn would_merge_with_settles_against_the_running_result() {
    let fx = Fixture::new();
    let base = fx.commit_on(&fx.base, &[("receipts.lock", "base\n")], "receipt base", None);
    fx.set_branch("main", &base);
    fx.set_branch("integration", &base);
    let first = fx.commit_on(&base, &[("receipts.lock", "first\n")], "first", Some("r1"));
    fx.set_branch("zone/land", &first);
    let first = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, None).unwrap());
    let second = fx.commit_on(&base, &[("receipts.lock", "second\n")], "second", Some("r2"));
    fx.set_branch("zone/join", &second);
    let second = made(squash_with_commit_hooks(&fx.land_git(), &refs(), "join", ACTOR, None).unwrap());
    let before = fx.raw(&["for-each-ref", "--format=%(refname) %(objectname)"]);
    assert_eq!(
        would_merge_with(&fx.land_git(), &refs(), &first, std::slice::from_ref(&second)).unwrap(),
        WouldMergeWith::Conflicted {
            step: 2,
            commit: oid(&second.commit.to_string()),
            files: vec![PathBuf::from("receipts.lock")]
        }
    );
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result = would_merge_with_settling(&fx.land_git(), &refs(), &first, &[second], &Receipts(&matcher)).unwrap();
    assert_eq!(result.answer, WouldMergeWith::Clean);
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    assert_eq!(fx.raw(&["for-each-ref", "--format=%(refname) %(objectname)"]), before);
}
