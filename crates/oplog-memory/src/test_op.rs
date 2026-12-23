use wuji_api::GitObjects;
use wuji_types::{Op, RefMove};

pub(crate) fn test_op(git: &impl GitObjects) -> Op {
    let tree = git.tree_of_files(&[]).unwrap();
    let new = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
    Op {
        op_id: "op-1".into(), key: "topic".into(), kind: "move".into(), actor: "tester".into(),
        reason: "create topic".into(), at: 10,
        moves: vec![RefMove { refname: "refs/heads/topic".into(), old: None, new }],
    }
}
