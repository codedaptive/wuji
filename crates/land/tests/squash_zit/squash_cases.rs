// codechi:test zit
use crate::fixture::{made, refs, Fixture, ACTOR, SQUASH_REF, ZONE};
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::{read_squash, squash_with_commit_hooks_settling, SquashAnswer};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{MergeTreeOutcome, Receipts, Settled};

#[test]
fn squash_with_commit_hooks_settling_makes_conflicts_or_has_nothing() {
    for name in ["requests", "no requests", "conflict", "nothing"] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let origin_files = if name == "conflict" { vec![("o", "origin\n"), ("f", "origin\n")] } else { vec![("o", "origin\n")] };
        let origin = fx.commit_on(&fx.base, &origin_files, "origin", None);
        fx.set_branch("main", &origin);
        let source = if name == "nothing" {
            origin.clone()
        } else {
            let zone_files = if name == "conflict" { vec![("z", "zone\n"), ("f", "zone\n")] } else { vec![("z", "zone\n")] };
            let first = fx.commit_on(&fx.base, &zone_files, "add z", (name == "requests").then_some("r2"));
            if name == "requests" {
                let second = fx.commit_on(&first, &[("y", "y\n")], "add y", Some("r1"));
                fx.commit_on(&second, &[("x", "x\n")], "add x", Some("r2"))
            } else { first }
        };
        fx.set_branch("zone/land", &source);
        if name == "conflict" {
            let tree = fx.git.tree_of(&source).unwrap();
            let answer = MergeTreeOutcome::Conflicted { tree, files: vec![PathBuf::from("f")] };
            join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer, settled: vec![] })));
        }
        let result = squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &Receipts(&|_: &Path| false)).unwrap();
        assert!(result.settled.is_empty(), "{name}");
        match name {
            "nothing" => assert_eq!(result.answer, SquashAnswer::Nothing { source: source.clone() }),
            "conflict" => assert_eq!(result.answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("f")] }),
            _ => {
                let squash = made(result.answer);
                let info = fx.git.commit_info(&squash.commit).unwrap();
                assert_eq!(info.parents, vec![origin.clone()], "{name}");
                assert_eq!(squash.source, source, "{name}");
                let expected = if name == "requests" { vec!["r2", "r1"] } else { vec![] };
                assert_eq!(squash.requests, expected, "{name}");
                assert_eq!(read_squash(&fx.git, &squash.commit).unwrap(), squash, "{name}");
                assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()), "{name}");
                for (path, contents) in [("base", "base\n"), ("f", "f\n"), ("o", "origin\n"), ("z", "zone\n")] {
                    let blob = fx.git.tree_entry(&info.tree, Path::new(path)).unwrap().unwrap();
                    assert_eq!(fx.git.object_bytes(&[blob]).unwrap(), vec![contents.as_bytes().to_vec()], "{name}: {path}");
                }
                let changed = if name == "requests" {
                    vec![PathBuf::from("x"), PathBuf::from("y"), PathBuf::from("z")]
                } else { vec![PathBuf::from("z")] };
                assert_eq!(fx.git.changed_files(&origin, &squash.commit).unwrap(), changed, "{name}");
            }
        }
        if name == "nothing" || name == "conflict" {
            assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None, "{name}");
        }
        assert_eq!(fx.git.read_ref("refs/heads/main").unwrap(), Some(origin), "{name}");
        assert_eq!(fx.git.read_ref("refs/heads/zone/land").unwrap(), Some(source), "{name}");
    }
}
