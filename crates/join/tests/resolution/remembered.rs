// codechi:test zit
use super::*;
use wuji_api::{FileSystem, GitRepo};

fn blob_id(f: &Fixture, commit: &Oid, path: &str) -> Oid {
    f.blob_id(commit, path).unwrap()
}

fn exercise(case: &str) {
    let r = if case == "add_add" {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("outside", b"old outside\n"), ("second", b"base second\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let bad = f.commit(&f.tree(&[("conflict", b"request\n"), ("outside", b"old outside\n"), ("second", b"base second\n")]), std::slice::from_ref(&base), "request\n", &author("Request", "1700000100 +0000"));
        let zone = f.commit(&f.tree(&[("conflict", b"zone\n"), ("outside", b"advanced zone work\n"), ("second", b"base second\n")]), std::slice::from_ref(&base), "zone\n", &author("Zone", "1700000400 +0000"));
        join_refs(&f, &zone, &bad);
        let answer = f.join(REQUEST_REF, ACTOR).unwrap();
        assert!(matches!(answer, JoinAnswer::Conflicted { .. }));
        Paused { f, path: "conflict".into(), base, tip: bad.clone(), bad, zone, extras: vec![] }
    } else { Paused::new("none") };
    r.first();
    r.f.write(&r.path, b"resolved\n");
    let resolved_tree = if case == "deleted" {
        r.f.tree(&[("outside", b"caller\n"), ("second", b"caller\n")])
    } else { r.caller_tree() };
    assert!(matches!(r.resolve(&resolved_tree).unwrap(), JoinAnswer::Rebased { .. }));
    let store = r.f.git.common_dir().unwrap().join("wuji/resolutions");
    let key = if case == "add_add" { None } else {
        Some(format!("{}-{}-{}", blob_id(&r.f, &r.base, &r.path), blob_id(&r.f, &r.zone, &r.path), blob_id(&r.f, &r.bad, &r.path)))
    };
    if case == "add_add" || case == "deleted" {
        assert_eq!(r.f.files.list(&store).unwrap().map_or(0, |entries| entries.len()), 0);
    } else if case == "same" {
        let resolved = blob_id(&r.f, &resolved_tree, &r.path);
        let entry = store.join(key.as_ref().unwrap());
        assert_eq!(r.f.files_read(&entry).unwrap(), format!("{resolved}\n").into_bytes());
    }
    let second_tree = if case == "different" {
        r.f.tree(&[(&r.path, b"different\n"), ("outside", b"old outside\n"), ("second", b"base second\n")])
    } else { r.f.git.commit_info(&r.bad).unwrap().tree };
    let second = r.f.commit(&second_tree, std::slice::from_ref(&r.base), "second request\n", &author("Second", "1700000500 +0000"));
    r.f.set_ref("refs/heads/second", &second);
    if case == "missing_blob" || case == "malformed" {
        let stored: &[u8] = if case == "missing_blob" { b"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\n" } else { b"not an id\n" };
        r.f.files_write(&store.join(key.unwrap()), stored);
    }
    let answer = r.f.join("refs/heads/second", ACTOR).unwrap();
    if case == "same" {
        assert!(matches!(answer, JoinAnswer::Rebased { .. }), "{answer:?}");
        assert!(r.f.files_read(&r.state_path()).is_none());
        let tip = r.f.git_ref("refs/heads/second").unwrap();
        assert_eq!(blob_id(&r.f, &tip, &r.path), blob_id(&r.f, &resolved_tree, &r.path));
    } else {
        assert!(matches!(answer, JoinAnswer::Conflicted { .. }), "case={case}: {answer:?}");
    }
}

#[test]
fn remembered_fill_survives_a_second_conflict_resolved_in_another_request() {
    let r = Paused::new("none");
    r.first();
    r.f.write(&r.path, b"remembered resolution\n");
    let first_tree = r.f.tree(&[(&r.path, b"remembered resolution\n"), ("outside", b"old outside\n"), ("second", b"base second\n")]);
    assert!(matches!(r.resolve(&first_tree).unwrap(), JoinAnswer::Rebased { .. }));

    let zone_tree = r.f.tree(&[(&r.path, b"zone\n"), ("outside", b"advanced zone work\n"), ("second", b"zone second\n")]);
    let zone = r.f.commit(&zone_tree, std::slice::from_ref(&r.base), "zone with second conflict\n", &author("Zone", "1700000400 +0000"));
    r.f.set_ref(ZONE_REF, &zone);
    let request_tree = r.f.tree(&[(&r.path, b"request\n"), ("outside", b"old outside\n"), ("second", b"request second\n")]);
    let request = r.f.commit(&request_tree, std::slice::from_ref(&r.base), "second request\n", &author("Second", "1700000500 +0000"));
    r.f.set_ref("refs/heads/second", &request);
    r.f.checkout("refs/heads/second");
    let answer = r.f.join("refs/heads/second", ACTOR).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { commit, files, .. } if commit == request && files == vec![PathBuf::from("second")]));
    assert!(matches!(r.resolve(&request_tree).unwrap(), JoinAnswer::FilesWritten { files, .. } if files == vec![PathBuf::from("second")]));
    r.f.write("second", b"second resolution\n");
    let caller_tree = r.f.tree(&[(&r.path, b"request\n"), ("outside", b"old outside\n"), ("second", b"second resolution\n")]);
    let JoinAnswer::Rebased { to, folder_tree: Some(folder_tree), .. } = r.resolve(&caller_tree).unwrap() else {
        panic!("expected resolved rebase with folder tree");
    };
    let info = r.f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![zone]);
    assert_eq!(info.tree, r.f.tree(&[(&r.path, b"remembered resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"second resolution\n")]));
    assert_eq!(folder_tree, r.f.tree(&[(&r.path, b"request\n"), ("outside", b"old outside\n"), ("second", b"second resolution\n")]));
}

macro_rules! cases {
    ($($name:ident => $case:literal),* $(,)?) => { $(#[test] fn $name() { exercise($case); })* };
}
cases! {
    same_blobs_are_remembered => "same",
    different_theirs_stays_conflicted => "different",
    added_on_both_sides_is_not_remembered => "add_add",
    deleted_resolution_is_not_remembered => "deleted",
    missing_stored_blob_is_unknown => "missing_blob",
    malformed_store_is_unknown => "malformed",
}
