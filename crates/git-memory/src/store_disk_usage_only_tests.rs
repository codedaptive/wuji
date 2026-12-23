// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{Person, RefUpdate};

#[test]
fn disk_usage_only() {
    let (git, _) = TestFiles::repo();
    let person = Person { name: "A".into(), email: "a".into(), date: Some("0 +0000".into()) };
    let blob = git.write_blob(b"body").unwrap();
    let tree = git.tree_of_files(&[("a".into(), blob)]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", Some(&person), Some(&person)).unwrap();
    let topic = "refs/heads/topic";
    let alias = "refs/heads/alias";
    let main = "refs/heads/main";
    let add = |name: &str, new| {
        git.update_refs(&[RefUpdate { refname: name.into(), old: None, new }]).unwrap();
    };
    add(topic, base.clone());
    assert_eq!(git.disk_usage_only(&[]).unwrap(), 0);
    assert_eq!(git.disk_usage_only(&[topic.into()]).unwrap(), 149);
    add(alias, base.clone());
    let both = [topic.into(), alias.into()];
    assert_eq!(git.disk_usage_only(&[topic.into()]).unwrap(), 0);
    assert_eq!(git.disk_usage_only(&both).unwrap(), 149);

    let child = git.commit_tree(&tree, &[base], "next", Some(&person), Some(&person)).unwrap();
    git.worktree_add(Path::new("linked"), &child, None).unwrap();
    assert_eq!(git.disk_usage_only(&both).unwrap(), 0);
    let tip = git.commit_tree(&tree, &[child], "main", None, None).unwrap();
    add(main, tip);
    assert_eq!(git.disk_usage_only(&[main.into()]).unwrap(), 0);

    let missing = "refs/heads/missing";
    let error = git.disk_usage_only(&[missing.into()]).unwrap_err();
    assert_eq!(error.code, Some(128));
    assert!(error.stderr.contains(missing));
    for (names, expected) in [
        (vec!["heads/x".into()], "not a full ref name: 'heads/x'"),
        (vec!["refs/heads/a b".into()], "not a plain ref name: 'refs/heads/a b'"),
        (vec!["refs/heads/a..b".into()], "not a plain ref name: 'refs/heads/a..b'"),
        (vec![missing.into(), "bad".into()], "not a full ref name: 'bad'"),
    ] {
        let error = git.disk_usage_only(&names).unwrap_err();
        assert_eq!(error.code, None, "{names:?}");
        assert_eq!(error.stderr, expected, "{names:?}");
    }
    for bad in ["@{", "\0", "\t", "^", "~", ":", "?", "*", "[", "\\"] {
        let name = format!("refs/heads/a{bad}b");
        let error = git.disk_usage_only(&[name.clone(), missing.into()]).unwrap_err();
        assert_eq!(error.code, None, "{name:?}");
        assert_eq!(error.stderr, format!("not a plain ref name: '{name}'"), "{name:?}");
    }
}
