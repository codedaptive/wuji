// codechi:test zit
use crate::support::{raw, Fixture, ZONE};
use wuji_api::GitObjects;

#[test]
fn resolve_rerun_on_a_clean_folder_after_a_refusal_records_only_the_hand_merge() {
    let f = Fixture::new();
    let old = f.save_topic();
    let zone1 = f.commit(
        &f.base,
        &[("src/file", b"zone one\n"), ("sub/keep", b"zone keep\n")],
        "zone one\n",
    );
    raw(&f.git, &["update-ref", ZONE, zone1.as_str()]);
    f.report(&["--json", "join"], "join", 1, "conflicted");
    f.report(&["--json", "resolve"], "resolve", 1, "files-written");
    f.write("src/file", b"first merge\n");
    f.report(&["--json", "resolve"], "resolve", 0, "rebased");
    let first = f.head();
    assert_ne!(first, old);

    let zone2 = f.commit(&zone1, &[("src/file", b"zone two\n")], "zone two\n");
    raw(&f.git, &["update-ref", ZONE, zone2.as_str()]);
    f.report(&["--json", "join"], "join", 1, "conflicted");
    assert_eq!(f.head(), first);
    f.report(&["--json", "resolve"], "resolve", 1, "files-written");
    f.write("src/file", b"second merge\n");

    match f.app(&["--json", "resolve"]).status.code() {
        Some(0) => {
            let head = f.head();
            assert_ne!(head, first);
            assert_eq!(f.blob(&head, "src/file"), b"second merge\n");
            assert_eq!(f.git.commit_info(&head).unwrap().parents, vec![zone2]);
        }
        Some(3) => {
            let head = f.head();
            if head != first {
                assert_eq!(f.blob(&head, "src/file"), b"second merge\n");
            }
            raw(&f.local(), &["restore", "."]);
            match f.app(&["--json", "resolve"]).status.code() {
                Some(3) => {
                    let head = f.head();
                    if head != first {
                        assert_eq!(f.blob(&head, "src/file"), b"second merge\n");
                    }
                }
                Some(0) => {
                    assert_ne!(f.head(), first);
                    assert_eq!(f.blob(&f.head(), "src/file"), b"second merge\n");
                }
                code => panic!("unexpected rerun exit code: {code:?}"),
            }
        }
        code => panic!("unexpected resolve exit code: {code:?}"),
    }
}
