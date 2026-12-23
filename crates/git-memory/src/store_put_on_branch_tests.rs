// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRemote, GitRepo};
use wuji_types::{OperationLabel, RefUpdate};

#[test]
fn put_on_branch() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    let tree = git.tree_of_files(&[("a".into(), git.write_blob(b"x").unwrap())]).unwrap();
    let id = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let name = "refs/heads/topic";
    git.update_refs(&[RefUpdate { refname: name.into(), old: None, new: id.clone() }]).unwrap();
    let label = OperationLabel { name: "WUJI_OP".into(), value: "test".into() };
    for (bad, why) in [("short", "not a full ref name: short"), ("refs/heads/no", "no such ref: refs/heads/no")] {
        assert_eq!(git.put_on_branch(dir, bad, Some(&label)).unwrap_err().stderr, why);
    }
    git.put_on_branch(dir, name, Some(&label)).unwrap();
    assert_eq!(git.labels(), [label]);
    assert_eq!(git.head(dir).unwrap(), (Some(name.into()), Some(id.clone())));
    assert_eq!(git.list_refs("refs/").unwrap(), [(id.clone(), name.into())]);
    assert_eq!(git.index_tree(dir).unwrap(), git.tree_of_files(&[]).unwrap());
    let other = git.at(&dir.join("other"));
    assert_eq!(other.rev_parse("HEAD").unwrap(), Some(id.clone()));
    let (client, _) = TestFiles::repo();
    client.add_remote("peer", &other);
    assert_eq!(client.ls_remote("peer", &["HEAD".into()]).unwrap(), [(id, "HEAD".into())]);
}
