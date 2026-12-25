// codechi:test zit
use crate::fixture::{refs, Fixture};
use crate::tree_with_files::tree_with_files;
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::would_merge_with_settling;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{
    ChangeId, MergeTreeOutcome, Receipts, RefUpdate, Settled, Squash, UpdateRefsOutcome, WouldMergeWith,
};

#[test]
fn would_merge_with_settling_previews_ordered_squashes() {
    for name in ["clean", "conflict", "settled"] {
        let fx = Fixture::new();
        let join = JoinMemory::new(&fx.git);
        let change = ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap();
        let first_files = if name == "settled" { vec![("f", "first\n"), ("receipts.lock", "first\n")] } else { vec![("f", "first\n")] };
        let second_files = match name {
            "conflict" => vec![("f", "second\n")],
            "settled" => vec![("other", "second\n"), ("receipts.lock", "second\n")],
            _ => vec![("other", "second\n")],
        };
        let first_source = fx.commit_on(&fx.base, &first_files, "first", None);
        let second_source = fx.commit_on(&fx.base, &second_files, "second", None);
        let first_tree = fx.git.tree_of(&first_source).unwrap();
        let second_tree = fx.git.tree_of(&second_source).unwrap();
        let first_commit = fx.git.commit_tree(&first_tree, &[fx.base.clone()], "first\n\nWuji-Zone: land\n", None, None).unwrap();
        let second_commit = fx.git.commit_tree(&second_tree, &[fx.base.clone()], "second\n\nWuji-Zone: join\n", None, None).unwrap();
        let first = Squash { commit: first_commit, source: first_source, change_id: change.clone(), requests: vec!["r1".into()] };
        let second = Squash { commit: second_commit.clone(), source: second_source, change_id: change, requests: vec!["r2".into()] };
        let updates = [
            RefUpdate { refname: "refs/wuji/squash/land".into(), new: first.commit.clone(), old: None },
            RefUpdate { refname: "refs/wuji/squash/join".into(), new: second.commit.clone(), old: None },
        ];
        assert_eq!(fx.git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated, "{name}");
        let before = fx.git.list_refs("refs/").unwrap();
        let blob = fx.git.write_blob(b"second\n").unwrap();
        let merged = tree_with_files(&fx.git, &first_tree, &[("other".into(), blob)]);
        let paths = if name == "settled" { vec![PathBuf::from("receipts.lock")] } else { vec![] };
        if name != "clean" {
            let answer = if name == "conflict" {
                MergeTreeOutcome::Conflicted { tree: merged, files: vec![PathBuf::from("f")] }
            } else { MergeTreeOutcome::Clean(merged) };
            join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer, settled: paths.clone() })));
        }
        let ref_names = before.iter().map(|(_, name)| name.clone()).collect::<Vec<_>>();
        let bytes_before = fx.git.disk_usage_only(&ref_names).unwrap();
        let matcher = |p: &Path| name == "settled" && p == Path::new("receipts.lock");
        let result = would_merge_with_settling(&fx.git, &join, &refs(), &first, &[second], &Receipts(&matcher)).unwrap();
        let expected = if name == "conflict" {
            WouldMergeWith::Conflicted { step: 2, commit: second_commit, files: vec![PathBuf::from("f")] }
        } else { WouldMergeWith::Clean };
        assert_eq!(result.answer, expected, "{name}");
        assert_eq!(result.settled, paths, "{name}");
        let after = fx.git.list_refs("refs/").unwrap();
        assert_eq!(after, before, "{name}");
        let ref_names_after = after.iter().map(|(_, name)| name.clone()).collect::<Vec<_>>();
        assert_eq!(fx.git.disk_usage_only(&ref_names_after).unwrap(), bytes_before, "{name}");
        assert_eq!(fx.git.read_ref("refs/heads/integration").unwrap(), Some(fx.base.clone()), "{name}");
    }
}
