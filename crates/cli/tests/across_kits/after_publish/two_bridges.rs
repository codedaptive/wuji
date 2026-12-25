// codechi:test rit
use super::fixture::World;
use crate::support::{oid, raw};
use wuji_api::{GitHistory, GitObjects};
use wuji_types::Oid;

const LINE: [&str; 5] = [
    "c1: work saved at join",
    "bridge one",
    "c2: work saved at join",
    "bridge two",
    "c3: work saved at join",
];

fn subjects(w: &World, line: &[Oid]) -> Vec<String> {
    line.iter().map(|id| w.s.f.git.commit_info(id).unwrap().message.lines().next().unwrap().to_string()).collect()
}

#[test]
fn two_bridge_merges_on_zone_b_replay_on_the_first_parent_line_after_publish() {
    let w = World::new();
    let git = &w.s.f.git;
    w.lag_b_join("c1", &[("src/c1", b"one\n")]);
    let p1 = w.s.f.commit(&w.s.f.base, &[("sub/p1", b"partner one\n")], "partner one\n");
    let b1 = w.bridge(&p1, "bridge one\n");
    w.lag_b_join("c2", &[("src/c2", b"two\n")]);
    let p2 = w.s.f.commit(&w.s.f.base, &[("sub/p2", b"partner two\n")], "partner two\n");
    let b2 = w.bridge(&p2, "bridge two\n");
    w.lag_b_join("c3", &[("src/c3", b"three\n")]);
    for bridge in [&b1, &b2] {
        let info = git.commit_info(bridge).unwrap();
        assert_eq!(info.tree, git.tree_of(&info.parents[0]).unwrap(), "a bridge adds no content");
    }

    w.lag_core(&[("src/file", b"published\n")]);
    let (_, origin) = w.publish();
    let old = w.tip("b");
    let report = w.after(0, "after-published");
    assert!(report.strings("moved").contains(&"b".into()));
    assert!(report.strings("conflicted").is_empty());
    let tip = w.tip("b");

    let base = git.merge_base(&old, &origin).unwrap().unwrap();
    assert_eq!(subjects(&w, &git.first_parent_list(&base, &old).unwrap()), LINE);
    let line = git.first_parent_list(&origin, &tip).unwrap();
    assert_eq!(subjects(&w, &line), LINE);

    let bridges = [
        (&b1, 1, vec![line[0].clone(), p1]),
        (&b2, 3, vec![line[2].clone(), p2]),
    ];
    for (original, at, parents) in bridges {
        let original = git.commit_info(original).unwrap();
        let replayed = git.commit_info(&line[at]).unwrap();
        assert_eq!(replayed.parents, parents, "{}", original.message);
        assert_eq!(replayed.tree, git.tree_of(&line[at - 1]).unwrap(), "{}", original.message);
        assert_eq!((replayed.message, replayed.author), (original.message, original.author));
    }

    let expected = oid(&raw(git, &["merge-tree", "--write-tree", old.as_str(), origin.as_str()]));
    assert_eq!(git.commit_info(&tip).unwrap().tree, expected);
    w.folder_at(&w.b, &tip, &[("src/c1", b"one\n"), ("src/c2", b"two\n"), ("src/c3", b"three\n"), ("src/file", b"published\n")]);
}
