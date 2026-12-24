// codechi:test zit
use git_memory::GitMemory;
use land::{read_squash, SquashError};
use wuji_api::GitObjects;
use wuji_types::{ChangeId, Oid};

#[test]
fn read_squash_reads_the_message_or_names_its_refusal() {
    let source = "4444444444444444444444444444444444444444";
    let change = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
    let rows = [
        (
            "requests in message order",
            format!("land: 2 requests\n\n- r2: add z\n- r1: add y\n\nWuji-Change-Id: {change}\nWuji-Squash-Of: {source}\n"),
            Some(vec!["r2", "r1"]),
            "",
        ),
        (
            "no requests",
            format!("land: 0 requests\n\nWuji-Change-Id: {change}\nWuji-Squash-Of: {source}\n"),
            Some(vec![]),
            "",
        ),
        (
            "legacy squash of",
            format!("land: 0 requests\n\nWuji-Change-Id: {change}\nMortar-Squash-Of: {source}\n"),
            Some(vec![]),
            "",
        ),
        (
            "missing squash of",
            format!("land: 0 requests\n\nWuji-Change-Id: {change}\nWuji-Zone: land\n"),
            None,
            "missing",
        ),
        (
            "malformed legacy change id",
            format!("land: 0 requests\n\nMortar-Change-Id: not-a-change-id\nWuji-Squash-Of: {source}\n"),
            None,
            "change",
        ),
        (
            "mismatched request count",
            format!("land: 2 requests\n\n- r1: x\n\nWuji-Change-Id: {change}\nWuji-Squash-Of: {source}\n"),
            None,
            "requests",
        ),
    ];
    for (name, message, requests, refusal) in rows {
        let git = GitMemory::new("/repo");
        let tree = git.tree_of_files(&[]).unwrap();
        let commit = git.commit_tree(&tree, &[], &message, None, None).unwrap();
        match (read_squash(&git, &commit), requests, refusal) {
            (Ok(squash), Some(requests), _) => {
                assert_eq!(squash.commit, commit, "{name}");
                assert_eq!(squash.source, Oid::parse(source).unwrap(), "{name}");
                assert_eq!(squash.change_id, ChangeId::parse(change).unwrap(), "{name}");
                assert_eq!(squash.requests, requests, "{name}");
            }
            (Err(SquashError::TrailerMissing { commit: named, trailer }), None, "missing") => {
                assert_eq!(named, commit, "{name}");
                assert_eq!(trailer, "Wuji-Squash-Of", "{name}");
            }
            (Err(SquashError::TrailerMalformed { commit: named, trailer, value }), None, "change") => {
                assert_eq!(named, commit, "{name}");
                assert_eq!(trailer, "Wuji-Change-Id", "{name}");
                assert_eq!(value, "not-a-change-id", "{name}");
            }
            (Err(SquashError::RequestsMalformed { commit: named }), None, "requests") => {
                assert_eq!(named, commit, "{name}");
            }
            (result, _, _) => panic!("{name}: unexpected result {result:?}"),
        }
    }
}
