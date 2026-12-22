// codechi:test zit
use crate::fixture::{commit, repo, tree};
use gitio::{Git, MergeRules, MergeTreeOutcome};
use std::path::{Path, PathBuf};

#[test]
fn merge_tree_union() {
    crate::rows([
        ("computed base", false),
        ("explicit base refusal", true),
    ], |explicit| {
        let r = repo();
        let base_jin: &[u8] = if explicit { b"[[check]]\nid='a'\nx=0\n" } else { b"[[check]]\nid='a'\n" };
        let theirs_jin: &[u8] = if explicit { b"[[check]]\nid='a'\nx=2\n" } else { b"[[check]]\nid='a'\n[[check]]\nid='b'\n" };
        let base_tree = tree(&r.git, &[("jin.toml", base_jin), ("src/a", b"base\n")]);
        let base = commit(&r.git, &base_tree, &[], "base\n");
        let ours_tree = tree(&r.git, &[("jin.toml", b"[[check]]\nid='a'\nx=1\n"), ("src/a", b"ours\n")]);
        let ours = commit(&r.git, &ours_tree, &[base.clone()], "ours\n");
        let theirs_tree = tree(&r.git, &[("jin.toml", theirs_jin), ("src/a", b"theirs\n")]);
        let theirs = commit(&r.git, &theirs_tree, &[base.clone()], "theirs\n");
        let merge_base = explicit.then_some(&base);
        let original = r.git.merge_tree(&base, merge_base, &ours, &theirs).unwrap();
        assert!(matches!(&original, MergeTreeOutcome::Conflicted { files, .. }
            if files == &[PathBuf::from("jin.toml"), PathBuf::from("src/a")]));
        let mut rules = MergeRules::default();
        rules.union_tables.insert("jin.toml".into(), "check".into());
        let git = Git::new(&r.git.repo).with_merge_rules(rules.clone());
        let result = git.merge_tree(&base, merge_base, &ours, &theirs).unwrap();
        if explicit {
            assert_eq!(result, original);
            let diagnostics = rules.diagnostics();
            assert_eq!(diagnostics.len(), 1);
            assert!(diagnostics[0].starts_with("jin.toml: "));
            assert!(diagnostics[0].contains("id \"a\""));
        } else {
            let MergeTreeOutcome::Conflicted { tree, files } = result else { panic!("expected conflict") };
            assert_eq!(files, vec![PathBuf::from("src/a")]);
            let blob = git.tree_entry(&tree, Path::new("jin.toml")).unwrap().unwrap();
            assert_eq!(git.object_bytes(&[blob]).unwrap(), vec![b"[[check]]\nid='a'\nx=1\n[[check]]\nid='b'\n".to_vec()]);
            assert!(rules.diagnostics().is_empty());
        }
    });
}
