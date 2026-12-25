// codechi:test rit
mod fixture;
#[path = "../common/support/with_land_log.rs"]
mod with_land_log;
#[path = "../common/support/with_op_log.rs"]
mod with_op_log;
#[path = "../common/support/with_store.rs"]
mod with_store;

use fixture::{bytes, Fixture, ZONE};
use join::Join;
use std::{fs, path::{Path, PathBuf}};
use testkit::{raw_git, RawGitOpts};
use with_op_log::with_op_log;
use with_store::with_store;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{LandRefs, LockName, Receipts, ZoneMove, ZoneRequests, ZoneResolved};

#[test]
fn resolve_zone_replay_with_replay_mapped_continued_keeps_staged_resolution_and_bridge_partner() {
    let f = Fixture::new();
    let git = &f.git;
    let folder = &f.repo.path;
    let originals = [&f.conflict, &f.partner, &f.bridge, &f.tip]
        .map(|id| (id.clone(), git.commit_info(id).unwrap()));
    let receipts = Receipts(&|_: &Path| false);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zone = ZoneRequests { zone: "core".into(), requests: vec![] };
    with_land_log::with_land_log(git, |log| log.with_lock(&LockName::Join("core".into()), "continuation-rit", || {
        log.recover().unwrap();
            let join = Join::new(git, log, &System);
            let (moves, pauses) = land::after_publish_pausing(
                git, log, &join, &refs, &zone, &[], "continuation-rit", &receipts,
            ).unwrap();
            assert_eq!(moves.len(), 1);
            assert_eq!(pauses.len(), 1);
            assert!(matches!(&moves[0].answer, ZoneMove::Conflicted { tip, commit, .. }
                if tip == &f.tip && commit == &f.conflict));
            let pause = &pauses[0];
            assert_eq!(pause.files, vec![PathBuf::from("a.txt")]);
            assert!(pause.remaining.contains(&f.bridge));
            assert_eq!(git.read_ref(ZONE).unwrap(), Some(f.tip.clone()));
            let state = land::pause_zone_replay(git, &System, folder, pause).unwrap();
            let old_tree = git.tree_of(&f.tip).unwrap();
            let written = land::resolve_zone_replay(
                git, log, &join, &System, folder, &old_tree, "continuation-rit", &receipts, &[],
            ).unwrap();
            assert_eq!(written.answer, ZoneResolved::FilesWritten {
                written: vec![PathBuf::from("a.txt")], skipped: vec![], gitlinks: vec![],
            });
            assert!(state.exists());
            fs::write(folder.join("a.txt"), b"staged resolution\n").unwrap();
            raw_git(folder, &["add", "a.txt"], &RawGitOpts::default());
            fs::write(folder.join("untracked.txt"), b"keep untracked work\n").unwrap();
            let staged_tree = git.index_tree(folder).unwrap();
            let index = raw_git(folder, &["ls-files", "--stage", "-z"], &RawGitOpts::default()).stdout;

            let continued = land::resolve_zone_replay(
                git, log, &join, &System, folder, &staged_tree, "continuation-rit", &receipts, &[],
            ).unwrap();

            let ZoneResolved::Moved {
                zone_move: ZoneMove::Moved { zone, old, new, rebase }, folder_tree, not_replayed,
            } = continued.answer else {
                panic!("real Join must finish the paused zone replay");
            };
            assert!(not_replayed.is_empty());
            assert_eq!(zone, "core");
            assert_eq!(old, f.tip);
            assert!(rebase.is_empty());
            assert_eq!(git.read_ref(ZONE).unwrap(), Some(new.clone()));
            let tail = git.commit_info(&new).unwrap();
            assert_eq!(tail.parents.len(), 1);
            let bridge_id = &tail.parents[0];
            let bridge = git.commit_info(bridge_id).unwrap();
            assert_eq!(bridge.parents.len(), 2);
            assert_eq!(bridge.parents[1], f.partner);
            let resolved_id = &bridge.parents[0];
            let resolved = git.commit_info(resolved_id).unwrap();
            assert_eq!(resolved.parents, vec![f.origin.clone()]);
            assert_eq!(bridge.tree, resolved.tree);
            assert_eq!(bridge.message, originals[2].1.message);
            assert_eq!(bridge.author, originals[2].1.author);
            assert_eq!(tail.message, originals[3].1.message);
            assert!(git.is_ancestor(&f.partner, &new).unwrap());
            for (source, replayed) in [(&f.conflict, resolved_id), (&f.bridge, bridge_id), (&f.tip, &new)] {
                assert_ne!(source, replayed);
                assert_eq!(git.read_ref(&format!("refs/wuji/replayed/core/{source}")).unwrap(), Some(replayed.clone()));
            }
            assert_eq!(git.read_ref(&format!("refs/wuji/replayed/core/{}", f.partner)).unwrap(), None);
            for tree in [&tail.tree, &folder_tree] {
                for (path, expected) in [("a.txt", "staged resolution\n"), ("published.txt", "published\n"), ("tail.txt", "later work\n")] {
                    assert_eq!(bytes(git, tree, path), expected.as_bytes(), "{path}");
                }
                assert_eq!(git.tree_entry(tree, Path::new("partner.txt")).unwrap(), None);
            }
            assert_eq!(git.index_tree(folder).unwrap(), staged_tree);
            assert_eq!(raw_git(folder, &["ls-files", "--stage", "-z"], &RawGitOpts::default()).stdout, index);
            assert_eq!(fs::read(folder.join("a.txt")).unwrap(), b"staged resolution\n");
            assert_eq!(fs::read(folder.join("tail.txt")).unwrap(), b"later work\n");
            assert_eq!(fs::read(folder.join("untracked.txt")).unwrap(), b"keep untracked work\n");
            assert!(!state.exists());
            for name in ["refs/heads/main", "refs/heads/integration"] {
                assert_eq!(git.read_ref(name).unwrap(), Some(f.origin.clone()));
            }
            for (id, original) in &originals {
                assert_eq!(&git.commit_info(id).unwrap(), original);
            }
        Ok::<(), std::io::Error>(())
    })).unwrap();
}
