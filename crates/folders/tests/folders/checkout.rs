// codechi:test zit
use crate::support::{assert_branch_op, assert_ordinary, folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::{read_checkout_record, read_folder_record};
use folders::make_checkout_folder_waiting;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo, LogOps};
use wuji_types::{CheckoutRecord, FolderError};

#[test]
fn make_checkout_folder_is_sparse_to_its_paths_on_its_own_branch_and_leaves_the_parent() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/topic", None, &f.head);
    let path = f.top.join("checkout");
    let record = make_checkout_folder_waiting(
        &setup(&f, &path), folder_log!(f), "refs/heads/topic", "refs/heads/fix-a", &["kit/zone".into()], &f.head,
        FOLDERS_WAIT,
    ).unwrap();
    let expected = CheckoutRecord {
        branch: "refs/heads/fix-a".into(),
        parent: "refs/heads/topic".into(),
        base: f.head.clone(),
        paths: vec!["kit/zone".into()],
        actor: "folder-integration-caller".into(),
    };
    assert_eq!(record, expected);
    assert_ordinary(&f, &path, "fix-a", &f.head, &["kit/zone"]);
    assert!(f.files.entry(&path.join("kit/dependency")).unwrap().is_none());
    let log = f.log.read_op_log().unwrap();
    assert_branch_op(&log.records, "fix-a", &f.head);
    assert_eq!(f.git.read_ref("refs/heads/topic").unwrap(), Some(f.head.clone()));
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_checkout_record(&*f.files, &git_dir).unwrap(), Some(expected));
    assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap(), None);
}

#[test]
fn make_checkout_folder_refuses_an_existing_branch_and_a_missing_parent_before_writing() {
    for (existing_branch, parent) in [(true, "refs/heads/topic"), (false, "refs/heads/gone")] {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/topic", None, &f.head);
        if existing_branch {
            set_ref(f.git, "refs/heads/fix-a", None, &f.head);
        }
        let path = f.top.join("not-made");
        let error = make_checkout_folder_waiting(
            &setup(&f, &path), folder_log!(f), parent, "refs/heads/fix-a", &["kit/zone".into()], &f.head, FOLDERS_WAIT,
        ).unwrap_err();
        match (existing_branch, error) {
            (true, FolderError::BranchExists { branch }) => assert_eq!(branch, "refs/heads/fix-a"),
            (false, FolderError::ParentMissing { parent }) => assert_eq!(parent, "refs/heads/gone"),
            (case, error) => panic!("existing_branch={case}: {error:?}"),
        }
        assert!(f.files.entry(&path).unwrap().is_none(), "existing_branch={existing_branch}");
        assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path));
        assert_eq!(
            f.git.read_ref("refs/heads/fix-a").unwrap(),
            if existing_branch { Some(f.head.clone()) } else { None },
        );
    }
}
