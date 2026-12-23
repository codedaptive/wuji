// codechi:test zit
use super::*;
use wuji_api::{GitRepo, LogOps};
use wuji_types::{GitError, ValuedRecord};

fn blob(f: &Fixture, object: &Oid, path: &str) -> String {
    f.blob_id(object, path).unwrap().to_string()
}

fn key(r: &Paused, path: &str, theirs: &Oid) -> String {
    format!("{}-{}-{}", blob(&r.f, &r.base, path), blob(&r.f, &r.zone, path), blob(&r.f, theirs, path))
}

fn entry_path(r: &Paused, key: &str) -> PathBuf {
    r.f.git.common_dir().unwrap().join("wuji/resolutions").join(key)
}

fn done(r: &Paused) -> ValuedRecord {
    r.f.log.read_valued_log().unwrap().records.into_iter()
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
        let entry = entry_path(&r, &key);
        let previous_tree = r.f.tree(&[("value", b"previous\n"), ("later", b"later\n")]);
        let previous = blob(&r.f, &previous_tree, "value");
        let later = blob(&r.f, &previous_tree, "later");
        if case == "previous" {
            r.f.files_write(&entry, format!("{previous}\n").as_bytes());
        }
        r.first();
        r.f.write(&r.path, b"resolved\n");
        let tree = r.caller_tree();
        assert!(matches!(r.resolve(&tree).unwrap(), JoinAnswer::Rebased { .. }));
        let op = done(&r);
        let before = if case == "previous" { previous.as_str() } else { "none" };
        assert_values(&op, &[(format!("resolution {key}"), format!("{before} {}", blob(&r.f, &tree, &r.path)))]);
        if case == "later" { r.f.files_write(&entry, format!("{later}\n").as_bytes()); }
        let answer = join::put_back_resolutions(r.f.git, &*r.f.files, &op).unwrap();
        assert_eq!(answer.put_back, if case == "later" { vec![] } else { vec![key.clone()] }, "{case}");
        assert_eq!(answer.kept, if case == "later" { vec![key.clone()] } else { vec![] }, "{case}");
        let expected = match case { "previous" => Some(format!("{previous}\n").into_bytes()), "later" => Some(format!("{later}\n").into_bytes()), _ => None };
        assert_eq!(r.f.files_read(&entry), expected, "{case}");
        let again = join::put_back_resolutions(r.f.git, &*r.f.files, &op).unwrap();
        assert!(again.put_back.is_empty(), "{case}");
        assert_eq!(again.kept, answer.kept, "{case}");
        assert_eq!(r.f.files_read(&entry), expected, "{case}");
        if case == "absent" {
            let tree = r.f.git.commit_info(&r.bad).unwrap().tree;
            let second = r.f.commit(&tree, std::slice::from_ref(&r.base), "second request\n", &author("Second", "1700000500 +0000"));
            r.f.set_ref("refs/heads/second", &second);
            let answer = r.f.join("refs/heads/second", ACTOR).unwrap();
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
    r.f.write(&r.path, b"first resolution\n");
    let first = r.f.tree(&[("conflict", b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"request second\n"), ("one", b"one\n"), ("two", b"two\n")]);
    assert!(matches!(r.resolve(&first).unwrap(), JoinAnswer::Conflicted { .. }));
    assert!(matches!(r.resolve(&first).unwrap(), JoinAnswer::FilesWritten { .. }));
    r.f.write("second", b"final second resolution\n");
    let last = r.f.tree(&[("conflict", b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"final second resolution\n"), ("one", b"one\n"), ("two", b"two\n")]);
    assert!(matches!(r.resolve(&last).unwrap(), JoinAnswer::Rebased { .. }));
    let op = done(&r);
    assert_values(&op, &[(format!("resolution {first_key}"), format!("none {}", blob(&r.f, &first, "conflict"))),
        (format!("resolution {second_key}"), format!("none {}", blob(&r.f, &last, "second")))]);
    let answer = join::put_back_resolutions(r.f.git, &*r.f.files, &op).unwrap();
    assert_eq!(answer.put_back, vec![first_key.clone(), second_key.clone()]);
    assert!(answer.kept.is_empty());
    for key in [first_key, second_key] { assert!(r.f.files_read(&entry_path(&r, &key)).is_none()); }
}

#[test]
fn repeat_after_refused_final_op_keeps_resolution_values() {
    let r = Paused::new("none");
    let key = key(&r, &r.path, &r.bad);
    r.first();
    r.f.write(&r.path, b"resolved\n");
    let tree = r.caller_tree();
    r.f.git.fail_once("update_refs", GitError::refusal(vec![], "ref transaction refused"));
    assert!(r.resolve(&tree).is_err());
    assert!(matches!(r.resolve(&tree).unwrap(), JoinAnswer::Rebased { .. }));
    let expected = vec![(format!("resolution {key}"), format!("none {}", blob(&r.f, &tree, &r.path)))];
    let records: Vec<_> = r.f.valued().into_iter().filter(|op| op.record.kind == "join-rebase").collect();
    let phases: Vec<_> = records.iter().map(|op| &op.record.phase).collect();
    assert_eq!(phases, vec![&OpPhase::Intent, &OpPhase::Intent, &OpPhase::Done]);
    for op in &records { assert_values(op, &expected); }
}
