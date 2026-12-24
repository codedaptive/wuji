// codechi:test zit
use git_memory::GitMemory;
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::{would_merge_settling, LandRefs, Squash, WouldMerge};
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{ChangeId, MergeTreeOutcome, Receipts, RefUpdate, Settled, UpdateRefsOutcome};

#[test]
fn would_merge_settling_reports_clean_conflicted_and_settled_merges() {
    for (name, integration_file, zone_file, expected, settled) in [
        ("clean", "f", "other", WouldMerge::Yes, false),
        ("conflicted", "f", "f", WouldMerge::No { files: vec![PathBuf::from("f")] }, false),
        ("receipt settled", "f", "f", WouldMerge::Yes, true),
        ("receipt unmatched", "receipts.lock", "receipts.lock", WouldMerge::No { files: vec![PathBuf::from("receipts.lock")] }, false),
    ] {
        let git = GitMemory::new("/repo");
        let join = JoinMemory::new(&git);
        let blob = git.write_blob(b"base\n").unwrap();
        let tree = git.tree_of_files(&[("f".into(), blob.clone()), ("other".into(), blob.clone()), ("receipts.lock".into(), blob)]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let blob = git.write_blob(b"integration\n").unwrap();
        let tree = git.tree_with_blobs(&tree, &[(integration_file.into(), blob)]).unwrap();
        let integration = git.commit_tree(&tree, &[base.clone()], "integration\n", None, None).unwrap();
        let base_tree = git.tree_of(&base).unwrap();
        let blob = git.write_blob(b"zone\n").unwrap();
        let zone_tree = git.tree_with_blobs(&base_tree, &[(zone_file.into(), blob)]).unwrap();
        let commit = git.commit_tree(&zone_tree, &[base.clone()], "zone\n", None, None).unwrap();
        let refname = "refs/heads/integration";
        assert_eq!(git.update_refs(&[RefUpdate {
            refname: refname.into(), new: integration.clone(), old: None,
        }]).unwrap(), UpdateRefsOutcome::Updated, "{name}");
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let squash = Squash {
            commit: commit.clone(), source: commit,
            change_id: ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap(), requests: vec!["r1".into()],
        };
        let paths = if settled { vec![PathBuf::from("f")] } else { vec![] };
        if name != "clean" {
            let answer = if settled {
                MergeTreeOutcome::Clean(tree.clone())
            } else {
                MergeTreeOutcome::Conflicted { tree: tree.clone(), files: vec![PathBuf::from(zone_file)] }
            };
            join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer, settled: paths.clone() })));
        }
        let matcher = |path: &Path| settled && path == Path::new("f");
        let result = would_merge_settling(&git, &join, &refs, &squash, &Receipts(&matcher)).unwrap();
        assert_eq!(result.answer, expected, "{name}");
        assert_eq!(result.settled, paths, "{name}");
        assert_eq!(git.read_ref(refname).unwrap(), Some(integration), "{name}");
    }
}
