// codechi:test zit
use wuji_api::{GitHistory, GitObjects};
use crate::fixture::{commit, repo, set_ref, tree};
use std::{fs, path::Path};
use wuji_types::ReplayOutcome;

#[test]
fn replay_union_driver_from_onto() {
    crate::rows([("attributes from onto", true), ("attributes from topic", false)], |from_onto| {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("log.txt", b"base\n")]), &[], "base\n");
        let onto = commit(&r.git, &tree(&r.git, &[
            ("log.txt", b"base\nonto\n"), (".gitattributes", b"log.txt merge=union\n"),
        ]), std::slice::from_ref(&base), "onto\n");
        let topic = commit(&r.git, &tree(&r.git, &[("log.txt", b"base\ntopic\n")]),
            std::slice::from_ref(&base), "topic\n");
        set_ref(&r.git, "refs/heads/topic", &topic);
        fs::write(r.path.join(".gitattributes"), b"log.txt -merge\n").unwrap();
        let source = if from_onto { &onto } else { &topic };
        let outcome = r.git.replay(source, &onto, &base, "refs/heads/topic").unwrap();
        if from_onto {
            let ReplayOutcome::Replayed(updates) = outcome else { panic!("expected replay") };
            assert_eq!(updates.len(), 1);
            assert_eq!(updates[0].refname, "refs/heads/topic");
            assert_eq!(updates[0].old, Some(topic));
            let result = r.git.tree_of(&updates[0].new).unwrap();
            let blob = r.git.tree_entry(&result, Path::new("log.txt")).unwrap().unwrap();
            assert_eq!(r.git.object_bytes(&[blob]).unwrap(), vec![b"base\nonto\ntopic\n".to_vec()]);
        } else {
            assert!(matches!(outcome, ReplayOutcome::Conflicted));
        }
        assert_eq!(fs::read(r.path.join(".gitattributes")).unwrap(), b"log.txt -merge\n");
    });
}
