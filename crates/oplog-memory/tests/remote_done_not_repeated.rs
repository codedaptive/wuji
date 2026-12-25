// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, IntentClose, Op, RefMove, RefUpdate, RemoteIntentOutcome, UpdateRefsOutcome};

#[test]
fn remote_done_not_repeated() {
    let mut failures = Vec::new();
    for row in ["apply", "apply_with_values", "apply_protected", "apply_protected_with_values", "apply_protected_with_step"] {
        let result = std::panic::catch_unwind(|| {
            let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
            let log = LogMemory::new(&git);
            let tree = git.tree_of_files(&[]).unwrap();
            let old = git.commit_tree(&tree, &[], "old\n", None, None).unwrap();
            let new = git.commit_tree(&tree, std::slice::from_ref(&old), "new\n", None, None).unwrap();
            let remote_ref = "refs/heads/remote";
            let local_ref = "refs/heads/local";
            let updates: Vec<_> = [remote_ref, local_ref].into_iter().map(|name| RefUpdate {
                refname: name.into(), old: None, new: old.clone(),
            }).collect();
            assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated, "{row}");
            let remote = Op {
                op_id: "remote".into(), key: "same-key".into(), kind: "move".into(),
                actor: "agent".into(), reason: "update".into(), at: 10,
                moves: vec![RefMove { refname: remote_ref.into(), old: Some(old.clone()), new: new.clone() }],
            };
            let RemoteIntentOutcome::Opened(intent) = log.open_remote_intent(&remote, "origin").unwrap()
                else { panic!("{row}: expected remote intent") };
            log.close_intent(&intent.record.op_id, IntentClose::Done).unwrap();
            let local = Op {
                op_id: "local".into(), moves: vec![RefMove {
                    refname: local_ref.into(), old: Some(old), new: new.clone(),
                }], ..remote
            };
            let apply = || match row {
                "apply" => log.apply(&local).unwrap(),
                "apply_with_values" => log.apply_with_values(&local, &[]).unwrap().outcome,
                "apply_protected" => log.apply_protected(&local, &[]).unwrap(),
                "apply_protected_with_values" => log.apply_protected_with_values(&local, &[], &[]).unwrap().outcome,
                "apply_protected_with_step" => log.apply_protected_with_step(&local, &[], &[], || Ok(())).unwrap().outcome,
                _ => unreachable!(),
            };
            let first = apply();
            let ApplyOutcome::Done(done) = first else { panic!("{row}: expected Done, got {first:?}") };
            assert_eq!(git.read_ref(local_ref).unwrap(), Some(new), "{row}");
            assert_eq!(apply(), ApplyOutcome::Repeated(done), "{row}");
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
