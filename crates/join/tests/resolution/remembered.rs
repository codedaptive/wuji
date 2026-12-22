// codechi:test rit
use super::*;

fn blob_id(f: &Fixture, commit: &Oid, path: &str) -> Oid {
    oid(&f.run(&["rev-parse", &format!("{commit}:{path}")]))
}

fn exercise(case: &str) {
    let r = if case == "add_add" {
        let f = Fixture::new();
        let base = f.commit(&f.tree(&[("outside", b"old outside\n"), ("second", b"base second\n")]), &[], "base\n", &author("Base", "1700000000 +0000"));
        let bad = f.commit(&f.tree(&[("conflict", b"request\n"), ("outside", b"old outside\n"), ("second", b"base second\n")]), std::slice::from_ref(&base), "request\n", &author("Request", "1700000100 +0000"));
        let zone = f.commit(&f.tree(&[("conflict", b"zone\n"), ("outside", b"advanced zone work\n"), ("second", b"base second\n")]), std::slice::from_ref(&base), "zone\n", &author("Zone", "1700000400 +0000"));
        join_refs(&f, &zone, &bad);
        let answer = caller(&f.git, || join::join(&f.git, &f.repo.path, JOIN_ZONE, REQUEST_REF, ACTOR)).unwrap();
        assert!(matches!(answer, JoinAnswer::Conflicted { .. }));
        Paused { f, path: "conflict".into(), base, tip: bad.clone(), bad, zone, extras: vec![] }
    } else { Paused::new("none") };
    r.first();
    fs::write(r.f.repo.path.join(&r.path), b"resolved\n").unwrap();
    let resolved_tree = if case == "deleted" {
        r.f.tree(&[("outside", b"caller\n"), ("second", b"caller\n")])
    } else { r.caller_tree() };
    assert!(matches!(r.resolve(&resolved_tree).unwrap(), JoinAnswer::Rebased { .. }));
    let store = r.f.repo.path.join(".git/wuji/resolutions");
    let key = if case == "add_add" { None } else {
        Some(format!("{}-{}-{}", blob_id(&r.f, &r.base, &r.path), blob_id(&r.f, &r.zone, &r.path), blob_id(&r.f, &r.bad, &r.path)))
    };
    if case == "add_add" || case == "deleted" {
        assert_eq!(fs::read_dir(&store).map(|entries| entries.count()).unwrap_or(0), 0);
    } else if case == "same" {
        let resolved = blob_id(&r.f, &resolved_tree, &r.path);
        let entry = store.join(key.as_ref().unwrap());
        assert!(entry.is_file(), "expected store entry {}", entry.display());
        assert_eq!(fs::read_to_string(entry).unwrap(), format!("{resolved}\n"));
    }
    let second_tree = if case == "different" {
        r.f.tree(&[(&r.path, b"different\n"), ("outside", b"old outside\n"), ("second", b"base second\n")])
    } else { r.f.git.commit_info(&r.bad).unwrap().tree };
    let second = r.f.commit(&second_tree, std::slice::from_ref(&r.base), "second request\n", &author("Second", "1700000500 +0000"));
    r.f.run(&["update-ref", "refs/heads/second", second.as_str()]);
    if case == "missing_blob" || case == "malformed" {
        fs::create_dir_all(&store).unwrap();
        fs::write(store.join(key.unwrap()), if case == "missing_blob" { "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\n" } else { "not an id\n" }).unwrap();
    }
    let answer = caller(&r.f.git, || join::join(&r.f.git, &r.f.repo.path, JOIN_ZONE, "refs/heads/second", ACTOR)).unwrap();
    if case == "same" {
        assert!(matches!(answer, JoinAnswer::Rebased { .. }), "{answer:?}");
        assert!(!r.state_path().exists());
        let tip = r.f.git.read_ref("refs/heads/second").unwrap().unwrap();
        assert_eq!(blob_id(&r.f, &tip, &r.path), blob_id(&r.f, &resolved_tree, &r.path));
    } else {
        assert!(matches!(answer, JoinAnswer::Conflicted { .. }), "case={case}: {answer:?}");
    }
}

#[test]
fn remembered_fill_survives_folder_move_after_another_conflict_is_resolved() {
    let r = Paused::new("none");
    r.first();
    fs::write(r.f.repo.path.join(&r.path), b"remembered resolution\n").unwrap();
    let first_tree = r.f.tree(&[(&r.path, b"remembered resolution\n"), ("outside", b"old outside\n"), ("second", b"base second\n")]);
    assert!(matches!(r.resolve(&first_tree).unwrap(), JoinAnswer::Rebased { .. }));

    let zone_tree = r.f.tree(&[(&r.path, b"zone\n"), ("outside", b"advanced zone work\n"), ("second", b"zone second\n")]);
    let zone = r.f.commit(&zone_tree, std::slice::from_ref(&r.base), "zone with second conflict\n", &author("Zone", "1700000400 +0000"));
    r.f.run(&["update-ref", ZONE_REF, zone.as_str()]);
    let request_tree = r.f.tree(&[(&r.path, b"request\n"), ("outside", b"old outside\n"), ("second", b"request second\n")]);
    let request = r.f.commit(&request_tree, std::slice::from_ref(&r.base), "second request\n", &author("Second", "1700000500 +0000"));
    r.f.run(&["update-ref", "refs/heads/second", request.as_str()]);
    r.f.run(&["checkout", "--force", "second"]);
    let answer = caller(&r.f.git, || join::join(&r.f.git, &r.f.repo.path, JOIN_ZONE, "refs/heads/second", ACTOR)).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { commit, files, .. } if commit == request && files == vec![PathBuf::from("second")]));
    assert!(matches!(r.resolve(&request_tree).unwrap(), JoinAnswer::FilesWritten { files, .. } if files == vec![PathBuf::from("second")]));
    fs::write(r.f.repo.path.join("second"), b"second resolution\n").unwrap();
    let caller_tree = r.f.tree(&[(&r.path, b"request\n"), ("outside", b"old outside\n"), ("second", b"second resolution\n")]);
    let JoinAnswer::Rebased { to, folder_tree: Some(folder_tree), .. } = r.resolve(&caller_tree).unwrap() else {
        panic!("expected resolved rebase with folder tree");
    };
    let moved = caller(&r.f.git, || {
        r.f.git.set_index(&r.f.repo.path, &folder_tree).map_err(JoinRunError::Git)?;
        r.f.git
            .folder_move_with_receipts(
                &r.f.repo.path,
                &folder_tree,
                &to,
                &|_: &std::path::Path| false,
            )
            .map_err(JoinRunError::Git)
    }).unwrap();
    assert_eq!(moved, gitio::FolderMoveOutcome::Moved);
    assert_eq!(fs::read(r.f.repo.path.join(&r.path)).unwrap(), b"remembered resolution\n");
    assert_eq!(fs::read(r.f.repo.path.join("second")).unwrap(), b"second resolution\n");
    // The whole folder has nothing to save: only the fixture's untracked local work (Fixture::anchor) shows.
    assert_eq!(r.f.run(&["status", "--porcelain"]), b"?? local-only\n");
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
