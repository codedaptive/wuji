// codechi:test zit

use git_memory::GitMemory;
use land::answer_rereview;
use wuji_api::GitObjects;
use wuji_types::RereviewError;

#[test]
fn answer_rereview_compares_change_ids_and_identical_trees() {
    let git = GitMemory::new("/repo");
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let reviewed = git.commit_tree(
        &tree, &[base.clone()], "reviewed\n\nWuji-Change-Id: kzlymxnwovpuqtrssrtqupvowxnymlzk\n", None, None,
    ).unwrap();
    let reworded = git.commit_tree(
        &tree, &[base.clone()], "reworded\n\nWuji-Change-Id: kzlymxnwovpuqtrssrtqupvowxnymlzk\n", None, None,
    ).unwrap();
    let other = git.commit_tree(
        &tree, &[base], "other\n\nWuji-Change-Id: zkzkzkzkzkzkzkzkzkzkzkzkzkzkzkzk\n", None, None,
    ).unwrap();
    assert_ne!(reviewed, reworded);

    for new in [&reviewed, &reworded] {
        let answer = answer_rereview(&git, &reviewed, new).unwrap();
        assert_eq!(answer.text, format!("nothing changed: {new} has the same tree and parents as {reviewed}\n"));
        assert!(answer.same_patch);
    }
    let result = answer_rereview(&git, &reviewed, &other);
    assert!(matches!(result, Err(RereviewError::NotSameChange { .. })), "{result:?}");
}
