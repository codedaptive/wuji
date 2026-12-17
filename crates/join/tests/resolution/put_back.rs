// codechi:test rit
use super::*;
use oplog::{OpPhase, ValuedRecord};

fn blob(f: &Fixture, object: &Oid, path: &str) -> String {
    oid(&f.run(&["rev-parse", &format!("{object}:{path}")])).to_string()
}

fn key(r: &Paused, path: &str, theirs: &Oid) -> String {
    format!("{}-{}-{}", blob(&r.f, &r.base, path), blob(&r.f, &r.zone, path), blob(&r.f, theirs, path))
}

fn done(r: &Paused) -> ValuedRecord {
    oplog::read_valued_log(&r.f.repo.path.join(".git")).unwrap().records.into_iter()
        .find(|op| op.record.kind == "join-rebase" && op.record.phase == OpPhase::Done).unwrap()
}

fn assert_values(op: &ValuedRecord, expected: &[(String, String)]) {
    assert_eq!(op.values[0].0, "folder_tree");
    assert_eq!(op.values[1].0, "join_state");
    assert!(!op.values[1].1.contains("\"resolutions\""));
    assert_eq!(&op.values[2..], expected);
}

#[test]
fn put_back_resolutions_restores_or_keeps_entries_and_repeats() {
    for case in ["absent", "previous", "later"] {
        let r = Paused::new("none");
        let key = key(&r, &r.path, &r.bad);
        let entry = r.f.repo.path.join(".git/wuji/resolutions").join(&key);
        let previous_tree = r.f.tree(&[("value", b"previous\n"), ("later", b"later\n")]);
        let previous = blob(&r.f, &previous_tree, "value");
        let later = blob(&r.f, &previous_tree, "later");
        if case == "previous" {
            fs::create_dir_all(entry.parent().unwrap()).unwrap();
            fs::write(&entry, format!("{previous}\n")).unwrap();
        }
        r.first();
        fs::write(r.f.repo.path.join(&r.path), b"resolved\n").unwrap();
        let tree = r.caller_tree();
        assert!(matches!(r.resolve(&tree).unwrap(), JoinAnswer::Rebased { .. }));
        let op = done(&r);
        let before = if case == "previous" { previous.as_str() } else { "none" };
        assert_values(&op, &[(format!("resolution {key}"), format!("{before} {}", blob(&r.f, &tree, &r.path)))]);
        if case == "later" { fs::write(&entry, format!("{later}\n")).unwrap(); }
        let answer = join::put_back_resolutions(&r.f.git, &op).unwrap();
        assert_eq!(answer.put_back, if case == "later" { vec![] } else { vec![key.clone()] }, "{case}");
        assert_eq!(answer.kept, if case == "later" { vec![key.clone()] } else { vec![] }, "{case}");
        let expected = match case { "previous" => Some(format!("{previous}\n").into_bytes()), "later" => Some(format!("{later}\n").into_bytes()), _ => None };
        assert_eq!(fs::read(&entry).ok(), expected, "{case}");
        let again = join::put_back_resolutions(&r.f.git, &op).unwrap();
        assert!(again.put_back.is_empty(), "{case}");
        assert_eq!(again.kept, answer.kept, "{case}");
        assert_eq!(fs::read(&entry).ok(), expected, "{case}");
        if case == "absent" {
            let tree = r.f.git.commit_info(&r.bad).unwrap().tree;
            let second = r.f.commit(&tree, std::slice::from_ref(&r.base), "second request\n", &author("Second", "1700000500 +0000"));
            r.f.run(&["update-ref", "refs/heads/second", second.as_str()]);
            let answer = caller(&r.f.git, || join::join(&r.f.git, &r.f.repo.path, JOIN_ZONE, "refs/heads/second", ACTOR)).unwrap();
            assert!(matches!(answer, JoinAnswer::Conflicted { commit, .. } if commit == second));
        }
    }
}

#[test]
fn two_resolve_rounds_record_in_order_and_put_back_both() {
    let r = Paused::new("conflict");
    let first_key = key(&r, &r.path, &r.bad);
    let second_key = key(&r, "second", &r.extras[1]);
    r.first();
    fs::write(r.f.repo.path.join(&r.path), b"first resolution\n").unwrap();
    let first = r.f.tree(&[("conflict", b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"request second\n"), ("one", b"one\n"), ("two", b"two\n")]);
    assert!(matches!(r.resolve(&first).unwrap(), JoinAnswer::Conflicted { .. }));
    assert!(matches!(r.resolve(&first).unwrap(), JoinAnswer::FilesWritten { .. }));
    fs::write(r.f.repo.path.join("second"), b"final second resolution\n").unwrap();
    let last = r.f.tree(&[("conflict", b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"final second resolution\n"), ("one", b"one\n"), ("two", b"two\n")]);
    assert!(matches!(r.resolve(&last).unwrap(), JoinAnswer::Rebased { .. }));
    let op = done(&r);
    assert_values(&op, &[(format!("resolution {first_key}"), format!("none {}", blob(&r.f, &first, "conflict"))),
        (format!("resolution {second_key}"), format!("none {}", blob(&r.f, &last, "second")))]);
    let answer = join::put_back_resolutions(&r.f.git, &op).unwrap();
    assert_eq!(answer.put_back, vec![first_key.clone(), second_key.clone()]);
    assert!(answer.kept.is_empty());
    for key in [first_key, second_key] { assert!(!r.f.repo.path.join(".git/wuji/resolutions").join(key).exists()); }
}

#[test]
fn repeat_after_refused_final_op_keeps_resolution_values() {
    let r = Paused::new("none");
    let key = key(&r, &r.path, &r.bad);
    r.first();
    fs::write(r.f.repo.path.join(&r.path), b"resolved\n").unwrap();
    let tree = r.caller_tree();
    let lock = r.f.repo.path.join(".git").join(format!("{REQUEST_REF}.lock"));
    fs::write(&lock, b"held\n").unwrap();
    assert!(r.resolve(&tree).is_err());
    fs::remove_file(lock).unwrap();
    assert!(matches!(r.resolve(&tree).unwrap(), JoinAnswer::Rebased { .. }));
    let expected = vec![(format!("resolution {key}"), format!("none {}", blob(&r.f, &tree, &r.path)))];
    let records: Vec<_> = oplog::read_valued_log(&r.f.repo.path.join(".git")).unwrap().records.into_iter()
        .filter(|op| op.record.kind == "join-rebase").collect();
    assert!(records.iter().any(|op| op.record.phase == OpPhase::Failed));
    assert!(records.iter().any(|op| op.record.phase == OpPhase::Done));
    for op in &records { assert_values(op, &expected); }
}
