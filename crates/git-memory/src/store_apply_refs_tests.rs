// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

#[test]
fn apply_refs() {
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    let missing = Oid::parse(&"a".repeat(40)).unwrap();
    for (case, old, new, expected) in [
        ("delete absent", None, Some(&zero), Err(None)),
        ("zero old", Some(zero.clone()), None, Ok(UpdateRefsOutcome::Updated)),
        ("missing object", None, Some(&missing), Err(Some(128))),
    ] {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let tree = git.tree_of_files(&[]).unwrap();
        let id = git.commit_tree(&tree, &[], "root", None, None).unwrap();
        let updates = [
            RefUpdate { refname: "refs/heads/a".into(), old: None, new: id.clone() },
            RefUpdate { refname: "refs/heads/b".into(), old, new: new.unwrap_or(&id).clone() },
        ];
        let result = git.update_refs(&updates);
        if let Err(error) = &result {
            assert!(error.args.is_empty(), "{case}");
            if error.code == Some(128) {
                assert!(error.stderr.contains(missing.as_str()), "{case}");
            }
        }
        assert_eq!(result.map_err(|error| error.code), expected, "{case}");
        for update in updates {
            assert_eq!(git.read_ref(&update.refname).unwrap(), expected.is_ok().then(|| id.clone()), "{case}");
        }
    }
}
