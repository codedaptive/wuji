// codechi:test zit
use crate::maintenance_support::records;
use crate::support::{commit_paths, folder_log, set_ref, setup, Fixture};
use folders::{
    make_request_folder_waiting, make_request_folder_on_waiting, make_zone_folder_waiting, need_waiting,
    read_recorded_base, rewrite_request_base,
};
use wuji_types::{FolderError, FolderKind, FolderRecord, Oid, RecordedBase, RequestPartner};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};

fn merges(f: &Fixture) -> (RecordedBase, RecordedBase) {
    set_ref(f.git, "refs/heads/zone/z", None, &f.head);
    let p1 = commit_paths(f.git, &f.head, &[("other/file", Some(b"partner one\n"))], "partner one");
    set_ref(f.git, "refs/heads/zone/p", None, &p1);
    let tree1 = f.git.tree_of(&p1).unwrap();
    let m1 = f.git.commit_tree(&tree1, &[f.head.clone(), p1.clone()], "merge one", None, None).unwrap();
    let p2 = commit_paths(f.git, &p1, &[("other/file", Some(b"partner two\n"))], "partner two");
    let tree2 = f.git.tree_of(&p2).unwrap();
    let m2 = f.git.commit_tree(&tree2, &[f.head.clone(), p2.clone()], "merge two", None, None).unwrap();
    (RecordedBase { base: m1, partners: vec![RequestPartner { zone: "p".into(), request: None, tip: p1 }] },
     RecordedBase { base: m2, partners: vec![RequestPartner { zone: "p".into(), request: None, tip: p2 }] })
}

fn expected(base: Oid) -> FolderRecord {
    FolderRecord { kind: FolderKind::Request, zone: "z".into(), request: Some("r".into()), base,
        work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: Some("zone/z".into()) }
}

fn assert_record_text(f: &Fixture, dir: &std::path::Path, folder: &std::path::Path, base: &Oid, partners: &str) {
    let text = String::from_utf8(f.files.read(&record_path(dir)).unwrap().unwrap()).unwrap();
    let volume = format!(",\"volume\":\"{}\"", f.files.volume_of(folder).unwrap());
    assert_eq!(text, format!("{{\"kind\":\"request\",\"zone\":\"z\",\"request\":\"r\",\"base\":\"{base}\",\"work_order_paths\":[\"kit/zone\"],\"needed_paths\":[],\"parent\":\"zone/z\"{volume}{partners}}}\n"));
}

#[test]
fn make_request_folder_on_cases() {
    for with_partner in [false, true] {
        let f = Fixture::new();
        let (merge, _) = merges(&f);
        let next_tip = merge.partners[0].tip.clone();
        let base = if with_partner { merge } else { RecordedBase { base: f.head.clone(), partners: vec![] } };
        let path = f.top.join("request");
        let s = setup(&f, &path);
        let paths = ["kit/zone".into()];
        let record = make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &paths, &base, FOLDERS_WAIT).unwrap();
        assert_eq!(record, expected(base.base.clone()));
        let branch = "refs/heads/req/z/r";
        assert_eq!(f.git.read_ref(branch).unwrap(), Some(base.base.clone()));
        assert_eq!(f.git.head(&path).unwrap().1, Some(base.base.clone()));
        let dir = f.git.git_dir(&path).unwrap();
        assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), Some(base.clone()));
        assert_eq!(read_folder_record(&*f.files, &dir).unwrap(), Some(record.clone()));
        let suffix = if with_partner { format!(",\"partners\":[\"p:{}\"]", base.partners[0].tip) } else { String::new() };
        assert_record_text(&f, &dir, &path, &base.base, &suffix);
        let bytes = f.files.read(&record_path(&dir)).unwrap().unwrap();
        let log = records(&f);
        f.git.sparse_set(&path, &["other".into()]).unwrap();
        assert!(f.files.entry(&path.join("kit/zone/file")).unwrap().is_none());
        assert_eq!(make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &paths, &base, FOLDERS_WAIT).unwrap(), record);
        assert_eq!(f.files.read(&path.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
        assert_eq!(records(&f), log);
        assert_eq!(f.git.read_ref(branch).unwrap(), Some(base.base.clone()));
        if with_partner {
            let other_base = RecordedBase { base: f.head.clone(), partners: base.partners.clone() };
            let other_partners = RecordedBase { base: base.base.clone(), partners: vec![] };
            let plain_tip = RecordedBase { base: f.head.clone(), partners: vec![] };
            for (name, wanted) in [("base", other_base), ("partners", other_partners), ("plain tip", plain_tip)] {
                let error = make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &paths, &wanted, FOLDERS_WAIT).unwrap_err();
                match (name, error) {
                    ("base" | "plain tip", FolderError::BranchExists { branch }) => assert_eq!(branch, "req/z/r"),
                    ("partners", FolderError::DifferentFolder { path: actual, existing }) => { assert_eq!(actual, path); assert_eq!(existing, record); },
                    (_, error) => panic!("{name}: {error:?}"),
                }
                assert_eq!(f.files.read(&record_path(&dir)).unwrap().unwrap(), bytes);
                assert_eq!(records(&f), log);
                assert_eq!(f.git.read_ref(branch).unwrap(), Some(base.base.clone()));
            }
        } else {
            set_ref(f.git, "refs/heads/zone/z", Some(&f.head), &next_tip);
            f.git.sparse_set(&path, &["other".into()]).unwrap();
            assert!(f.files.entry(&path.join("kit/zone/file")).unwrap().is_none());
            let new_tip = RecordedBase { base: next_tip, partners: vec![] };
            assert_eq!(make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &paths, &new_tip, FOLDERS_WAIT).unwrap(), record);
            assert_eq!(f.files.read(&path.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
            assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), Some(base.clone()));
            assert_eq!(f.files.read(&record_path(&dir)).unwrap().unwrap(), bytes);
            assert_eq!(records(&f), log);
            assert_eq!(f.git.read_ref(branch).unwrap(), Some(base.base.clone()));
        }
    }
}

#[test]
fn explicit_base_without_partners_sets_the_cut_and_refuses_a_different_folder() {
    let f = Fixture::new();
    let (mut base, other) = merges(&f);
    base.partners.clear();
    let path = f.top.join("request");
    let s = setup(&f, &path);
    let make = |request: &str, cone: &str, wanted: &RecordedBase| {
        make_request_folder_on_waiting(&s, folder_log!(f), "z", request, &[cone.into()], wanted, FOLDERS_WAIT)
    };
    assert_ne!(base.base, f.head);
    let record = expected(base.base.clone());
    assert_eq!(make("r", "kit/zone", &base).unwrap(), record);
    assert_eq!(f.git.read_ref("refs/heads/req/z/r").unwrap(), Some(base.base.clone()));
    assert_eq!(f.git.head(&path).unwrap().1, Some(base.base.clone()));
    let dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), Some(base));
    for (request, cone) in [("different", "kit/zone"), ("r", "other")] {
        let result = make(request, cone, &other);
        assert!(matches!(&result, Err(FolderError::DifferentFolder { path: at, existing })
            if at == &path && existing == &record), "{request} {cone}: {result:?}");
    }
}

#[test]
fn malformed_partner_refuses_a_plain_repeat() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/z", None, &f.head);
    let path = f.top.join("request");
    let s = setup(&f, &path);
    let base = RecordedBase { base: f.head.clone(), partners: vec![] };
    let make = || make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &["kit/zone".into()], &base, FOLDERS_WAIT);
    make().unwrap();
    let file = record_path(&f.git.git_dir(&path).unwrap());
    let malformed = format!(r#"{{"kind":"request","zone":"z","request":"r","base":"{}","work_order_paths":["kit/zone"],"needed_paths":[],"parent":"zone/z","partners":["p:nope"]}}"#, f.head);
    f.files.write_whole(&file, malformed.as_bytes()).unwrap();
    assert!(matches!(make(), Err(FolderError::Record { path, .. }) if path == file));
    assert_eq!(f.files.read(&file).unwrap().unwrap(), malformed.as_bytes());
}

#[test]
fn request_partner_is_recorded_and_distinguishes_repeats() {
    let f = Fixture::new();
    let (mut base, _) = merges(&f);
    base.partners[0].request = Some("r2".into());
    let path = f.top.join("request");
    let s = setup(&f, &path);
    let paths = ["kit/zone".into()];
    let record = make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &paths, &base, FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), Some(base.clone()));
    assert_record_text(&f, &dir, &path, &base.base, &format!(",\"partners\":[\"p/r2:{}\"]", base.partners[0].tip));
    let bytes = f.files.read(&record_path(&dir)).unwrap().unwrap();
    base.partners[0].request = None;
    assert!(matches!(make_request_folder_on_waiting(&s, folder_log!(f), "z", "r", &paths, &base, FOLDERS_WAIT),
        Err(FolderError::DifferentFolder { path: actual, existing }) if actual == path && existing == record));
    assert_eq!(f.files.read(&record_path(&dir)).unwrap().unwrap(), bytes);
}

#[test]
fn read_recorded_base_reads_old_record() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/z", None, &f.head);
    let path = f.top.join("request");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "z", "r", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    f.files.write_whole(&record_path(&dir), format!("{{\"kind\":\"request\",\"zone\":\"z\",\"request\":\"r\",\"base\":\"{}\",\"work_order_paths\":[\"kit/zone\"],\"needed_paths\":[],\"parent\":\"zone/z\"}}\n", f.head).as_bytes()).unwrap();
    assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), Some(RecordedBase { base: f.head.clone(), partners: vec![] }));
    assert_eq!(read_folder_record(&*f.files, &dir).unwrap(), Some(expected(f.head.clone())));
}

#[test]
fn rewrite_request_base_cases() {
    let f = Fixture::new();
    let (first, second) = merges(&f);
    let path = f.top.join("request");
    let old = make_request_folder_on_waiting(&setup(&f, &path), folder_log!(f), "z", "r", &["kit/zone".into()], &first, FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    for base in [second.clone(), RecordedBase { base: f.head.clone(), partners: vec![] }] {
        let mut expected = old.clone();
        expected.base = base.base.clone();
        assert_eq!(rewrite_request_base(f.git, &*f.files, &path, &base).unwrap(), expected);
        let suffix = if base.partners.is_empty() { String::new() } else { format!(",\"partners\":[\"p:{}\"]", base.partners[0].tip) };
        assert_record_text(&f, &dir, &path, &base.base, &suffix);
        assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), Some(base));
        assert_eq!(f.git.read_ref("refs/heads/req/z/r").unwrap(), Some(first.base.clone()));
    }
    let zone_path = f.top.join("zone");
    make_zone_folder_waiting(&setup(&f, &zone_path), folder_log!(f), "z", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    let zone_file = record_path(&f.git.git_dir(&zone_path).unwrap());
    let before = f.files.read(&zone_file).unwrap().unwrap();
    assert!(matches!(rewrite_request_base(f.git, &*f.files, &zone_path, &second), Err(FolderError::ZoneFolder { .. })));
    assert_eq!(f.files.read(&zone_file).unwrap().unwrap(), before);
}

#[test]
fn need_preserves_recorded_partners() {
    let f = Fixture::new();
    let (base, _) = merges(&f);
    let path = f.top.join("request");
    make_request_folder_on_waiting(&setup(&f, &path), folder_log!(f), "z", "r", &["kit/zone".into()], &base, FOLDERS_WAIT).unwrap();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap();
    assert_eq!(result.record.needed_paths, ["needed"]);
    assert_eq!(f.files.read(&path.join("needed/file")).unwrap().unwrap(), b"needed\n");
    assert_eq!(read_recorded_base(&*f.files, &f.git.git_dir(&path).unwrap()).unwrap(), Some(base));
}
