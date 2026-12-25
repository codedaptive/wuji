// codechi:test rit
//! bare_chain_top: Some(common) only when the main entry (the first) is bare.

use std::path::{Path, PathBuf};

use wuji_types::Worktree;

use super::bare_chain_top;

fn entry(bare: bool) -> Worktree {
    Worktree { bare, ..Worktree::default() }
}

#[test]
fn bare_chain_top_is_the_common_dir_only_for_a_bare_main_entry() {
    let rows: [(&str, Vec<Worktree>, Option<PathBuf>); 4] = [
        ("main entry bare", vec![entry(true)], Some(PathBuf::from("/store.git"))),
        ("main entry not bare", vec![entry(false)], None),
        ("bare entry not first", vec![entry(false), entry(true)], None),
        ("empty list", Vec::new(), None),
    ];
    for (case, worktrees, expected) in rows {
        assert_eq!(bare_chain_top(&worktrees, Path::new("/store.git")), expected, "{case}");
    }
}
