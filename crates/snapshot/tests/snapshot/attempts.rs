// codechi:test rit
use crate::support::{blob, op_records, read_file, read_ref, set_ref, write, Fixture};
use snapshot::{folder_saved_state, save, snapshot_folder};
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{OpPhase, OpResult, SaveRule, StatusPaths, DEFAULT_SIZE_CAP};

#[test]
fn attempts_have_independent_snapshot_chains_and_saved_reads_only_the_selected_ref() {
    let f = Fixture::new(&[]);
    let files = &*f.files;
    let request = snapshot_folder(f.git, &f.log, files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let request_ref = read_ref(&f, &f.refname);
    let mut target = f.target.clone();
    target.attempt = Some(3);
    let mut other = f.target.clone();
    other.attempt = Some(4);
    let selected_ref = "refs/wuji/trysnap/snapshot-zone/request-17/3";
    assert!(!folder_saved_state(f.git, files, &target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    write(&f, "root.txt", b"attempt three content\n");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let first = snapshot_folder(f.git, &f.log, files, &target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(first.written);
    assert_eq!(read_ref(&f, selected_ref), Some(first.commit.clone()));
    assert_eq!(
        f.git.commit_info(&first.commit).unwrap().parents,
        vec![f.head.clone()],
        "the request snapshot is not the previous attempt snapshot"
    );
    assert_eq!(blob(&f, &first.tree, "root.txt"), b"attempt three content\n");
    assert_eq!(read_ref(&f, &f.refname), request_ref);
    assert_eq!(read_ref(&f, "refs/wuji/trysnap/snapshot-zone/request-17/4"), None);
    assert!(folder_saved_state(f.git, files, &target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert!(!folder_saved_state(f.git, files, &other, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert!(!folder_saved_state(f.git, files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    let records_before = op_records(&f);
    let repeat = snapshot_folder(f.git, &f.log, files, &target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(!repeat.written);
    assert_eq!(repeat.commit, first.commit);
    assert_eq!(op_records(&f), records_before);
    write(&f, "root.txt", b"second attempt three content\n");
    let second = snapshot_folder(f.git, &f.log, files, &target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert_eq!(f.git.commit_info(&second.commit).unwrap().parents, vec![f.head.clone(), first.commit]);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(read_ref(&f, &f.refname), Some(request.commit.clone()));
    let own = snapshot_folder(f.git, &f.log, files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert_eq!(f.git.commit_info(&own.commit).unwrap().parents, vec![f.head.clone(), request.commit]);
    assert_eq!(read_ref(&f, selected_ref), Some(second.commit));
    assert!(folder_saved_state(f.git, files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert!(folder_saved_state(f.git, files, &target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    let records = op_records(&f);
    assert!(records.iter().all(|record| record.kind == "snapshot" && record.actor == "snapshot-caller"));
    assert_eq!(records.len(), 8);
    assert_eq!(records[2].moves[0].refname, selected_ref);
    assert_eq!(records[6].moves[0].refname, f.refname);
}

#[test]
fn attempt_saves_move_only_the_try_branch_and_inherit_the_requests_change_id_without_an_attempt_trailer() {
    for k in [1u32, 37] {
        let f = Fixture::new(&[]);
        let files = &*f.files;
        let id = "kkkkllllmmmmnnnnooooppppqqqqrrrr";
        let seed_message =
            format!("request seed\n\nWuji-Change-Id: {id}\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n");
        let head_tree = f.git.tree_of(&f.head).unwrap();
        let seed = f.git.commit_tree(&head_tree, std::slice::from_ref(&f.head), &seed_message, None, None).unwrap();
        let request_ref = "refs/heads/req/snapshot-zone/request-17";
        let branch_ref = format!("refs/heads/try/snapshot-zone/request-17/{k}");
        for name in [request_ref, f.refname.as_str(), branch_ref.as_str()] {
            set_ref(f.git, name, None, &seed);
        }
        f.git.put_on_branch(&f.top, &branch_ref, None).unwrap();
        let mut target = f.target.clone();
        target.attempt = Some(k);
        write(&f, "root.txt", b"attempt saved change\n");
        let saved = save(f.git, &f.log, files, &target, "Save attempt", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
        assert!(saved.written);
        assert_eq!(saved.change_id.as_ref().unwrap().as_str(), id);
        assert_eq!(read_ref(&f, &branch_ref), Some(saved.commit.clone()));
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.commit.clone()));
        assert_eq!(read_ref(&f, request_ref), Some(seed.clone()));
        assert_eq!(read_ref(&f, &f.refname), Some(seed.clone()));
        let info = f.git.commit_info(&saved.commit).unwrap();
        assert_eq!(info.parents, vec![seed]);
        assert_eq!(blob(&f, &info.tree, "root.txt"), b"attempt saved change\n");
        assert_eq!(
            info.message,
            format!("Save attempt\n\nWuji-Change-Id: {id}\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n")
        );
        let snapshot_ref = format!("refs/wuji/trysnap/snapshot-zone/request-17/{k}");
        let snap = read_ref(&f, &snapshot_ref).unwrap();
        assert_eq!(f.git.commit_info(&snap).unwrap().tree, saved.tree);
        assert!(folder_saved_state(f.git, files, &target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
        assert_eq!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
        let records = op_records(&f);
        assert_eq!(records.len(), 4);
        assert_eq!(records[0].moves[0].refname, snapshot_ref);
        assert_eq!(records[2].kind, "save");
        assert_eq!(records[2].moves[0].refname, branch_ref);
        assert_eq!(records[3].phase, OpPhase::Done);
        assert_eq!(records[3].result, Some(OpResult::Moved));
        let repeat = save(f.git, &f.log, files, &target, "No change", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
        assert!(!repeat.written);
        assert_eq!(repeat.commit, saved.commit);
        assert_eq!(op_records(&f), records);
        assert_eq!(read_file(&f, "root.txt"), Some(b"attempt saved change\n".to_vec()));
    }
}
