// codechi:test zit
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_checkout_folder_waiting, need_checkout_waiting, read_checkout_record};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{CheckoutRecord, FolderError, GitError};

#[test]
fn repeated_checkout_need_finishes_interrupted_sparse_add() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/topic", None, &f.head);
    let path = f.top.join("checkout");
    make_checkout_folder_waiting(
        &setup(&f, &path), folder_log!(f), "refs/heads/topic", "refs/heads/fix-a", &["kit/zone".into()], &f.head,
        FOLDERS_WAIT,
    ).unwrap();
    f.git.fail_once("sparse_add", GitError::refusal(vec!["sparse_add".into()], "interrupted"));
    let result = need_checkout_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::Git(_))), "{result:?}");
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_checkout_record(&*f.files, &git_dir).unwrap().unwrap().paths, ["kit/zone", "needed"]);
    assert!(f.files.entry(&path.join("needed/file")).unwrap().is_none());
    need_checkout_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], FOLDERS_WAIT).unwrap();
    assert!(f.files.entry(&path.join("needed/file")).unwrap().is_some());
    assert!(f.files.entry(&path.join("other/file")).unwrap().is_none());
}

#[test]
fn need_checkout_answers_the_record_with_the_added_paths_and_widens_the_cone() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/topic", None, &f.head);
    let path = f.top.join("checkout");
    make_checkout_folder_waiting(
        &setup(&f, &path), folder_log!(f), "refs/heads/topic", "refs/heads/fix-a", &["kit/zone".into()], &f.head,
        FOLDERS_WAIT,
    ).unwrap();
    let git_dir = f.git.git_dir(&path).unwrap();
    for (case, asked, recorded, cone) in [
        ("new path", "needed/", vec!["kit/zone", "needed"], Some(vec!["kit/zone", "needed"])),
        ("repeat", "needed", vec!["kit/zone", "needed"], Some(vec!["kit/zone", "needed"])),
        ("top-level file", "Cargo.toml", vec!["kit/zone", "needed", "Cargo.toml"], Some(vec!["kit/zone", "needed"])),
        ("whole tree", ".", vec!["kit/zone", "needed", "Cargo.toml", "."], None),
    ] {
        let record =
            need_checkout_waiting(f.git, folder_log!(f), &*f.files, &path, &[asked.into()], FOLDERS_WAIT).unwrap();
        let expected = CheckoutRecord {
            branch: "refs/heads/fix-a".into(),
            parent: "refs/heads/topic".into(),
            base: f.head.clone(),
            paths: recorded.into_iter().map(String::from).collect(),
            actor: "folder-integration-caller".into(),
        };
        assert_eq!(record, expected, "{case}");
        assert_eq!(read_checkout_record(&*f.files, &git_dir).unwrap(), Some(expected), "{case}");
        assert_eq!(f.git.is_sparse(&path).unwrap(), cone.is_some(), "{case}");
        if let Some(cone) = &cone {
            let cone = cone.iter().map(PathBuf::from).collect::<Vec<_>>();
            assert_eq!(f.git.sparse_list(&path).unwrap(), cone, "{case}");
        }
        assert!(f.files.entry(&path.join("needed/file")).unwrap().is_some(), "{case}");
        assert_eq!(f.files.entry(&path.join("other/file")).unwrap().is_some(), cone.is_none(), "{case}");
    }
    assert!(f.files.entry(&f.common.join("wuji/needs.jsonl")).unwrap().is_none());
}
