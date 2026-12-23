// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

#[test]
fn move_ref_before() {
    type Row<'a> = (&'a str, &'a str, usize, &'a str, bool, &'a [(&'a str, &'a str)]);
    let rows: [Row<'_>; 7] = [
        ("skip 0 moves the next read", "read_ref", 0, "new", false,
            &[("read_ref", "new"), ("read_ref", "new")]),
        ("skip 1 lets one read through", "read_ref", 1, "new", false,
            &[("read_ref", "old"), ("read_ref", "new"), ("read_ref", "new")]),
        ("to None deletes the ref", "read_ref", 0, "none", false,
            &[("read_ref", "none"), ("read_ref", "none")]),
        ("move on update_refs refuses the compare-and-swap", "update_refs", 0, "new", false,
            &[("update_refs", "stale"), ("read_ref", "new")]),
        ("without the hook the same update succeeds", "", 0, "new", false,
            &[("update_refs", "updated"), ("read_ref", "new")]),
        ("another method leaves read_ref alone until it is called", "list_refs", 0, "new", false,
            &[("read_ref", "old"), ("read_ref", "old"), ("list_refs", "new"), ("read_ref", "new")]),
        ("a move set on another handle fires on this one", "read_ref", 0, "new", true,
            &[("read_ref", "new")]),
    ];
    for (case, method, skip, to, via_other, steps) in rows {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let blob = git.write_blob(b"a").unwrap();
        let tree = git.tree_of_files(&[("a".into(), blob)]).unwrap();
        let old = git.commit_tree(&tree, &[], "old", None, None).unwrap();
        let new = git.commit_tree(&tree, &[], "new", None, None).unwrap();
        let main = "refs/heads/main";
        git.update_refs(&[RefUpdate { refname: main.into(), old: None, new: old.clone() }]).unwrap();
        let label = |id: Option<Oid>| match id {
            Some(id) if id == old => "old",
            Some(id) if id == new => "new",
            Some(_) => "other",
            None => "none",
        };
        let setter = if via_other { git.at(&git.repo().join("other")) } else { git.clone() };
        if !method.is_empty() {
            setter.move_ref_before(method, skip, main, (to == "new").then(|| new.clone()));
        }
        for (call, expected) in steps {
            let got = match *call {
                "read_ref" => label(git.read_ref(main).unwrap()),
                "list_refs" => label(
                    git.list_refs("refs/heads/").unwrap().into_iter().find(|(_, name)| name == main).map(|(id, _)| id),
                ),
                _ => match git.update_refs(&[RefUpdate { refname: main.into(), old: Some(old.clone()), new: new.clone() }]).unwrap() {
                    UpdateRefsOutcome::Updated => "updated",
                    UpdateRefsOutcome::Stale { refname } if refname == main => "stale",
                    UpdateRefsOutcome::Stale { .. } => "stale of another ref",
                },
            };
            assert_eq!(got, *expected, "{case}: {call}");
        }
    }
}
