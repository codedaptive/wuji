// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{
    zero_oid_like, ApplyOutcome, LockError, LockName, LockRecord, Op, OpPhase, OpResult, RefMove,
    RefUpdate, RenameError, UpdateRefsOutcome, RENAME_REFS_KIND,
};

enum Want {
    Nothing,
    FolderNotMoved,
    Held,
    Moved,
}

#[test]
fn move_old_refs() {
    for (row, old_refs, folder, rename_held, stalled, want) in [
        ("no old refs", false, None, false, false, Want::Nothing),
        ("no old refs, old folder left", false, Some("mortar"), false, false, Want::Nothing),
        ("old refs, old folder left", true, Some("mortar"), false, false, Want::FolderNotMoved),
        ("old refs, rename lock held", true, None, true, false, Want::Held),
        ("old refs", true, None, false, false, Want::Moved),
        ("open rename-refs intent settled first", true, None, false, true, Want::Moved),
    ] {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let tree = git.tree_of_files(&[]).unwrap();
        let a = git.commit_tree(&tree, &[], "a\n", None, None).unwrap();
        let b = git.commit_tree(&tree, &[], "b\n", None, None).unwrap();
        if old_refs {
            let updates = [("refs/mortar/a", &a), ("refs/mortar-backup/b", &b)].map(|(name, oid)| {
                RefUpdate { refname: name.into(), old: None, new: oid.clone() }
            });
            assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated, "{row}");
        }
        let before = git.list_refs("refs/").unwrap();
        let log = LogMemory::new(&git);
        log.set_old_folder(folder.map(PathBuf::from));
        let land_moves = vec![RefMove {
            refname: "refs/heads/landed".into(), old: None, new: a.clone(),
        }];
        if stalled {
            for (op_id, kind, key, moves) in [
                ("stalled-rename", RENAME_REFS_KIND, "rename-refs:stalled", vec![
                    RefMove { refname: "refs/wuji/a".into(), old: None, new: a.clone() },
                    RefMove {
                        refname: "refs/mortar/a".into(), old: Some(a.clone()),
                        new: zero_oid_like(&a).unwrap(),
                    },
                ]),
                ("stalled-land", "land", "land:stalled", land_moves.clone()),
            ] {
                log.set_open_intent(&Op {
                    op_id: op_id.into(), kind: kind.into(), key: key.into(),
                    actor: "tester".into(), reason: "stalled".into(), at: 10, moves,
                }, &[]);
            }
        }
        let other = LockRecord {
            pid: 42, host: "other-host".into(), key: "busy".into(), since: 7, start: None,
        };
        if rename_held {
            log.hold_lock(&LockName::Rename, other.clone());
        }

        let answer = log.move_old_refs("ccwuji");

        match want {
            Want::Nothing => assert_eq!(answer.unwrap(), None, "{row}"),
            Want::FolderNotMoved => assert!(matches!(answer,
                Err(RenameError::FolderNotMoved { old }) if old == Path::new("mortar")), "{row}"),
            Want::Held => assert!(matches!(answer,
                Err(RenameError::Lock(LockError::Held { holder, .. })) if holder == other), "{row}"),
            Want::Moved => {
                let Some(ApplyOutcome::Done(done)) = answer.unwrap() else {
                    panic!("{row}: expected Done");
                };
                assert_eq!(done.kind, "rename-refs", "{row}");
                assert_eq!(done.key, format!(
                    "rename-refs:refs/mortar/a={},refs/mortar-backup/b={}", a.as_str(), b.as_str(),
                ), "{row}");
                assert_eq!(done.actor, "ccwuji", "{row}");
                if stalled {
                    assert_eq!(log.open_intent("stalled-rename").unwrap(), None, "{row}");
                    assert_eq!(log.open_intent("stalled-land").unwrap(), Some(land_moves), "{row}");
                    let records = log.read_op_log().unwrap().records;
                    let failed = records.iter().position(|record| {
                        record.op_id == "stalled-rename" && record.phase == OpPhase::Failed
                    }).unwrap_or_else(|| panic!("{row}: missing failed rename"));
                    assert_eq!(records[failed].result, Some(OpResult::NotMoved {
                        refs: vec![("refs/wuji/a".into(), None),
                            ("refs/mortar/a".into(), Some(a.clone()))],
                    }), "{row}");
                    let done_position = records.iter().position(|record| record == &done)
                        .unwrap_or_else(|| panic!("{row}: missing done record"));
                    assert!(failed < done_position, "{row}");
                }
                for (name, value) in [
                    ("refs/wuji/a", Some(a)),
                    ("refs/wuji-backup/b", Some(b)),
                    ("refs/mortar/a", None),
                    ("refs/mortar-backup/b", None),
                ] {
                    assert_eq!(git.read_ref(name).unwrap(), value, "{row}: {name}");
                }
                assert_eq!(log.read_op_log().unwrap().records.last(), Some(&done), "{row}");
                assert_eq!(log.move_old_refs("ccwuji").unwrap(), None, "{row}: second call");
                continue;
            }
        }
        assert_eq!(git.list_refs("refs/").unwrap(), before, "{row}");
        assert!(log.read_op_log().unwrap().records.is_empty(), "{row}");
    }
}
