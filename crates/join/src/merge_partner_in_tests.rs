// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::merge_partner_in::merge_partner_in;
use crate::Receipts;
use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_types::MergeTreeOutcome;

#[test]
fn later_conflict_takes_receipts_from_the_zone_and_leaves_other_conflicts() {
    let git = GitMemory::new("repo");
    let receipt = "validation/jin/x.json";
    let src = "src/main.rs";
    let zone = commit(&git, &[], "zone", &[(receipt, "zone")]);
    let running = commit(&git, &[&zone], "first", &[(receipt, "first"), (src, "ours")]);
    let partner = commit(&git, &[&zone], "second", &[(receipt, "second"), (src, "theirs")]);
    let receipts = Receipts(&|p| p.starts_with("validation/jin"));
    let result = merge_partner_in(&git, &zone, &running, &partner, &receipts).unwrap();
    assert_eq!(result.answer, MergeTreeOutcome::Conflicted {
        tree: tree(&git, &[(receipt, "zone"), (src, "ours")]), files: vec![src.into()],
    });
    assert_eq!(result.settled, [PathBuf::from(receipt)]);
}
