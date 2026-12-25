// codechi:test zut

use std::path::PathBuf;

use ::join::PausedJoin;
use wuji_types::Oid;

use super::{finished_by_paused_join, MoveCause, PendingMove};

const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";
const COMMIT: &str = "3333333333333333333333333333333333333333";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn pending() -> PendingMove {
    PendingMove {
        request_ref: "refs/heads/req/cli/fix-1".to_string(),
        old: oid(OLD),
        new: oid(NEW),
        op_id: "op-1".to_string(),
        folder_tree: None,
        cause: MoveCause::Rebase,
    }
}

fn paused(request_tip: &str) -> PausedJoin {
    PausedJoin { commit: oid(COMMIT), request_tip: oid(request_tip), files: vec![PathBuf::from("src/file")] }
}

#[test]
fn finished_by_paused_join_is_true_only_for_a_paused_join_at_the_moves_new_tip() {
    let rows = [
        ("no paused join", None, false),
        ("paused at the new tip", Some(paused(NEW)), true),
        ("paused at the old tip", Some(paused(OLD)), false),
        ("paused at another tip", Some(paused(COMMIT)), false),
    ];
    for (name, paused, finished) in rows {
        assert_eq!(finished_by_paused_join(paused.as_ref(), &pending()), finished, "{name}");
    }
}
