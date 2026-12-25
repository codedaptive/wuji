// codechi:test zit
use crate::support::{op_records, read_ref, set_ref, write, Fixture};
use snapshot::{save, snapshot_folder};
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{SaveRule, SnapshotTarget, DEFAULT_SIZE_CAP};

#[test]
fn checkout_snapshot_writes_its_own_ref_and_repeats_without_an_op() {
    let f = Fixture::new(&[]);
    set_ref(f.git, "refs/heads/feature/x", None, &f.head);
    f.git.put_on_branch(&f.top, "refs/heads/feature/x", None).unwrap();
    let target = SnapshotTarget::Checkout {
        branch: "refs/heads/feature/x".into(),
        actor: "checkout-caller".into(),
    };
    let first = snapshot_folder(f.git, &f.log, &*f.files, &target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(first.written);
    assert_eq!(read_ref(&f, "refs/wuji/checkout-snap/feature/x"), Some(first.commit.clone()));
    let info = f.git.commit_info(&first.commit).unwrap();
    assert_eq!(info.message, "snapshot\n");
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert!(f.git.list_refs("refs/wuji/snap/").unwrap().is_empty());
    let records = op_records(&f);
    let repeat = snapshot_folder(f.git, &f.log, &*f.files, &target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(!repeat.written);
    assert_eq!(repeat.commit, first.commit);
    assert_eq!(read_ref(&f, "refs/wuji/checkout-snap/feature/x"), Some(first.commit));
    assert_eq!(op_records(&f), records);
    assert!(f.git.list_refs("refs/wuji/snap/").unwrap().is_empty());
}

#[test]
fn checkout_save_omits_trailers_even_when_head_has_request_trailers() {
    for (case, seed_message) in [
        ("plain head", None),
        (
            "request trailers on head",
            Some("request seed\n\nWuji-Change-Id: kkkkllllmmmmnnnnooooppppqqqqrrrr\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n"),
        ),
    ] {
        let f = Fixture::new(&[]);
        let parent = match seed_message {
            Some(message) => {
                let tree = f.git.tree_of(&f.head).unwrap();
                f.git.commit_tree(&tree, std::slice::from_ref(&f.head), message, None, None).unwrap()
            }
            None => f.head.clone(),
        };
        set_ref(f.git, "refs/heads/feature/x", None, &parent);
        f.git.put_on_branch(&f.top, "refs/heads/feature/x", None).unwrap();
        let target = SnapshotTarget::Checkout {
            branch: "refs/heads/feature/x".into(),
            actor: "checkout-caller".into(),
        };
        write(&f, "root.txt", b"checkout saved change\n");
        let saved = save(f.git, &f.log, &*f.files, &target, "Save work", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
        assert!(saved.written, "{case}");
        assert_eq!(saved.change_id, None, "{case}");
        assert_eq!(read_ref(&f, "refs/heads/feature/x"), Some(saved.commit.clone()), "{case}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.commit.clone()), "{case}");
        let info = f.git.commit_info(&saved.commit).unwrap();
        assert_eq!(info.message, "Save work\n", "{case}");
        assert_eq!(info.parents, vec![parent], "{case}");
    }
}
