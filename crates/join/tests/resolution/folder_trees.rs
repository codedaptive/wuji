// codechi:test zit
use super::*;
use wuji_api::FileSystem;
use wuji_types::Person;

#[test]
fn two_round_resolution_returns_every_rounds_paths_over_old_tip() {
    let Ready { r, caller_tree, folder_tree, chain } = ready();
    let to = assert_answer(r.resolve(&caller_tree).unwrap(), &r, &folder_tree);
    assert_chain(&r, &to, &chain);
    assert_one_rebase(&r, &to);
    assert_ne!(folder_tree, caller_tree);
    assert_ne!(folder_tree, r.f.git.commit_info(&to).unwrap().tree);
    assert_eq!(r.f.blob(&folder_tree, "outside"), b"old outside\n");
    assert_eq!(r.f.blob(&folder_tree, "one"), b"one\n");
}

#[test]
fn earlier_round_path_becoming_a_folder_refuses_the_final_handoff_and_keeps_the_pause() {
    let Ready { r, .. } = ready();
    let folder = r.f.top.join(&r.path);
    r.f.files.remove_file(&folder).unwrap();
    r.f.files.create_dir_all(&folder).unwrap();
    r.f.files_write(&folder.join("child"), b"earlier path is now a folder\n");
    let caller_tree = r.f.tree(&[("conflict/child", b"earlier path is now a folder\n"), ("second", b"final second resolution\n"),
        ("outside", b"old outside\n"), ("one", b"unrelated local edit\n"), ("two", b"two\n")]);
    let before = r.f.state(); let state = r.state_text(); let log = r.log();
    assert!(state.contains("\"files\":[\"second\"],\"all_files\":[\"conflict\",\"second\"]"));
    assert!(matches!(r.resolve(&caller_tree), Err(JoinRunError::ConflictedPathIsFolder { path }) if path == std::path::Path::new(&r.path)));
    r.f.assert_state(&before); assert_eq!(r.state_text(), state); assert_eq!(r.log(), log);
    assert_eq!(r.f.files_read(&folder.join("child")).unwrap(), b"earlier path is now a folder\n");
}

#[test]
fn a_failed_state_removal_after_the_final_two_round_op_repeats_the_same_folder_tree_from_durable_state() {
    let Ready { r, caller_tree, folder_tree, chain } = ready();
    super::interrupted::refuse_final_step(&r, &caller_tree, "after");
    let to = r.f.git_ref(REQUEST_REF).unwrap();
    assert_chain(&r, &to, &chain);
    let state = r.state_text();
    assert!(state.contains(&format!("\"rebased_to\":\"{to}\",\"folder_tree\":\"{folder_tree}\"")));
    assert!(state.contains("\"all_files\":[\"conflict\",\"second\"]"));
    r.f.write(&r.path, b"<<<<<<< later edit must not be reread\n");
    let invalid_tree = Oid::parse(&"f".repeat(40)).unwrap();
    assert_eq!(assert_answer(r.resolve(&invalid_tree).unwrap(), &r, &folder_tree), to);
    assert_one_rebase(&r, &to);
    assert_eq!(r.f.read(&r.path).unwrap(), b"<<<<<<< later edit must not be reread\n");
    assert!(matches!(r.resolve(&invalid_tree), Err(JoinRunError::NothingToResolve { .. })),
        "once the state is removed, resolve does not recover the folder tree from the op");
}

struct Ready { r: Paused, caller_tree: Oid, folder_tree: Oid, chain: Vec<Expected> }
struct Expected { tree: Oid, message: &'static str, author: Person }
fn ready() -> Ready {
    let r = Paused::new("conflict"); r.first();
    r.f.write(&r.path, b"first resolution\n");
    let first_caller = r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"request second\n"), ("one", b"one\n"), ("two", b"two\n")]);
    let answer = r.resolve(&first_caller).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { commit, files, .. } if commit == r.extras[1] && files == vec![PathBuf::from("second")]));
    assert!(r.state_text().contains("\"files\":[\"second\"],\"all_files\":[\"conflict\",\"second\"]"));
    let answer = r.resolve(&first_caller).unwrap();
    assert!(matches!(answer, JoinAnswer::FilesWritten { files, .. } if files == vec![PathBuf::from("second")]));
    r.f.write("second", b"final second resolution\n");
    r.f.write("one", b"unrelated local edit\n");
    let caller_tree = r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"final second resolution\n"), ("one", b"unrelated local edit\n"), ("two", b"two\n")]);
    let folder_tree = r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"final second resolution\n"), ("one", b"one\n"), ("two", b"two\n")]);
    let chain = vec![
        Expected { tree: r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"zone second\n")]),
            message: "conflicted message\n", author: author("Zoë", "1700000100 -0530") },
        Expected { tree: r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"zone second\n"), ("one", b"one\n")]),
            message: "one message\n", author: author("One", "1700000200 +0000") },
        Expected { tree: r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"final second resolution\n"), ("one", b"one\n"), ("two", b"two\n")]),
            message: "two message\n", author: author("Two", "1700000300 +0000") },
    ];
    Ready { r, caller_tree, folder_tree, chain }
}
fn assert_chain(r: &Paused, tip: &Oid, chain: &[Expected]) {
    let mut id = tip.clone();
    for expected in chain.iter().rev() {
        let info = r.f.git.commit_info(&id).unwrap();
        assert_eq!((&info.tree, info.message.as_str(), &info.author), (&expected.tree, expected.message, &expected.author), "{id}");
        assert_eq!(r.f.committer(&id), "git-memory <git-memory@example.invalid>", "{id}");
        let [parent] = info.parents.as_slice() else { panic!("{id} must have one parent: {:?}", info.parents) };
        id = parent.clone();
    }
    assert_eq!(id, r.zone);
}
fn assert_answer(answer: JoinAnswer, r: &Paused, folder_tree: &Oid) -> Oid {
    let JoinAnswer::Rebased { request_ref, from, to, folder_tree: actual_tree, .. } = answer else { panic!("expected Rebased") };
    assert_eq!(request_ref, REQUEST_REF); assert_eq!(from, r.tip);
    assert_eq!(actual_tree, Some(folder_tree.clone()));
    to
}
