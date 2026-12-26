// codechi:test zut

use std::path::PathBuf;

use wuji_types::{Oid, PausedJoin};

use super::index_back_tree::index_back_tree;
use super::{MoveCause, PendingMove};

const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";
const COMMIT: &str = "3333333333333333333333333333333333333333";
const TREE: &str = "4444444444444444444444444444444444444444";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn pending(folder_tree: Option<&str>) -> PendingMove {
    PendingMove {
        request_ref: "refs/heads/req/cli/fix-1".to_string(),
        old: oid(OLD),
        new: oid(NEW),
        op_id: "op-1".to_string(),
        folder_tree: folder_tree.map(oid),
        cause: MoveCause::Rebase,
    }
}

fn paused(request_tip: &str) -> PausedJoin {
    PausedJoin { commit: oid(COMMIT), request_tip: oid(request_tip), files: vec![PathBuf::from("src/file")] }
}

#[test]
fn index_back_tree_is_the_folder_tree_only_when_no_join_is_paused() {
    let rows = [
        ("folder_tree, no paused join", Some(TREE), None, Some(oid(TREE))),
        ("no folder_tree, no paused join", None, None, None),
        ("folder_tree, paused at another tip", Some(TREE), Some(paused(OLD)), None),
        ("folder_tree, paused at the new tip", Some(TREE), Some(paused(NEW)), None),
    ];
    for (name, folder_tree, paused, tree) in rows {
        assert_eq!(index_back_tree(&pending(folder_tree), paused.as_ref()), tree.as_ref(), "{name}");
    }
}
