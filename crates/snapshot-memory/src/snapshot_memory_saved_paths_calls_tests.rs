// codechi:test zut
use crate::{SavedPathsCall, SnapshotMemory};
use wuji_api::SnapshotOps;
use wuji_types::Oid;

const PARENT: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const TREE: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

#[test]
fn saved_paths_calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_saved_paths(Ok(vec![]));
    snapshot.answer_saved_paths(Ok(vec![]));
    let _ = snapshot.saved_paths(&oid(PARENT), &oid(TREE));
    let _ = snapshot.saved_paths(&oid(COMMIT), &oid(PARENT));
    assert_eq!(snapshot.saved_paths_calls(), vec![
        SavedPathsCall {
            head_tree: oid("1111111111111111111111111111111111111111"),
            tree: oid("3333333333333333333333333333333333333333"),
        },
        SavedPathsCall {
            head_tree: oid("2222222222222222222222222222222222222222"),
            tree: oid("1111111111111111111111111111111111111111"),
        },
    ]);
}
