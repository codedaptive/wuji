// codechi:test zut
use crate::merge_store::MergeStore;
use crate::{GitError, MergeRules, MergeTreeOutcome, Oid};
use std::path::Path;

fn id(n: &str) -> Oid {
    Oid::parse(&n.repeat(40)).unwrap()
}

struct Store;
impl MergeStore for Store {
    fn merge_base(&self, _: &Oid, _: &Oid) -> Result<Option<Oid>, GitError> {
        Ok(Some(id("1")))
    }
    fn table_inputs(
        &self,
        path: &Path,
        base: &Oid,
        _: &Oid,
        _: &Oid,
        _: &Oid,
    ) -> Result<Option<[Vec<u8>; 3]>, GitError> {
        assert_eq!(path, Path::new("jin.toml"));
        let theirs = if base == &id("1") {
            "[[check]]\nid='b'\n"
        } else {
            "[[check]]\nid='a'\nx=2\n"
        };
        Ok(Some([
            vec![],
            b"[[check]]\nid='a'\n".to_vec(),
            theirs.as_bytes().to_vec(),
        ]))
    }
    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> {
        assert_eq!(bytes, b"[[check]]\nid='a'\n[[check]]\nid='b'\n");
        Ok(id("4"))
    }
    fn tree_with_blobs(&self, tree: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        assert_eq!(tree, &id("5"));
        assert_eq!(blobs, &[("jin.toml".into(), id("4"))]);
        Ok(id("6"))
    }
}

#[test]
fn uses_explicit_or_computed_base_and_removes_only_resolved_paths() {
    let mut rules = MergeRules::default();
    rules.union_tables.insert("jin.toml".into(), "check".into());
    let conflict = MergeTreeOutcome::Conflicted {
        tree: id("5"),
        files: vec!["jin.toml".into(), "src/a".into()],
    };
    let answer = rules.apply(&Store, None, &id("2"), &id("3"), conflict.clone()).unwrap();
    assert_eq!(
        answer,
        MergeTreeOutcome::Conflicted {
            tree: id("6"),
            files: vec!["src/a".into()]
        }
    );
    assert!(rules.diagnostics().is_empty());
    assert_eq!(
        rules
            .apply(&Store, Some(&id("7")), &id("2"), &id("3"), conflict.clone())
            .unwrap(),
        conflict
    );
    assert!(rules.diagnostics()[0].contains("id \"a\""));
}
