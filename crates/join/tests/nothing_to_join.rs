// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::{path::Path, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{BaseJoinAnswer, BaseJoinWith, JoinAnswer, Oid, Receipts, RefUpdate, RequestBase, Settled};

const ZONE_REF: &str = "refs/heads/zone/join";
const REQUEST_REF: &str = "refs/heads/request/one";
const SNAP_REF: &str = "refs/wuji/snap/keep";

struct Fixture {
    git: GitMemory,
    files: Arc<Memory>,
}

impl Fixture {
    fn new() -> Self {
        let files = Arc::new(Memory::new());
        Self { git: GitMemory::new(top()).with_files(files.clone()), files }
    }

    fn commit(&self, parent: Option<&Oid>, content: &[u8], message: &str) -> Oid {
        let blob = self.git.write_blob(content).unwrap();
        let tree = self.git.tree_of_files(&[("file".into(), blob)]).unwrap();
        let parents: Vec<_> = parent.into_iter().cloned().collect();
        self.git.commit_tree(&tree, &parents, message, None, None).unwrap()
    }

    fn set_ref(&self, name: &str, id: &Oid) {
        self.git.update_refs(&[RefUpdate { refname: name.into(), old: None, new: id.clone() }]).unwrap();
    }
}

fn top() -> &'static Path {
    Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}

fn assert_nothing_moved(f: &Fixture, log: &LogMemory<'_, GitMemory>, refs: Vec<(Oid, String)>, count: usize, snap: Oid, label: &str) {
    assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "{label}");
    assert_eq!(log.read_valued_log().unwrap().records.len(), count, "{label}");
    assert_eq!(f.files.read(&f.git.git_dir(top()).unwrap().join("wuji-join.json")).unwrap(), None, "{label}");
    assert_eq!(f.git.read_ref(SNAP_REF).unwrap(), Some(snap), "{label}");
}

#[test]
fn partner_free_form_nothing_to_join_rows() {
    let mut failures = Vec::new();
    for label in ["a", "c-still", "c-moved"] {
        let row = std::panic::catch_unwind(|| {
        let f = Fixture::new();
        let zone = f.commit(None, b"zone", "zone");
        let request = f.commit(Some(&zone), b"zone", "empty");
        let zone_tip = match label {
            "a" => f.commit(Some(&request), b"advanced", "zone after request"),
            "c-moved" => f.commit(Some(&zone), b"advanced", "zone advanced"),
            _ => zone.clone(),
        };
        f.set_ref(ZONE_REF, &zone_tip);
        f.set_ref(REQUEST_REF, &request);
        f.set_ref(SNAP_REF, &zone);
        let base = RequestBase { base: zone.clone(), partners: vec![] };
        let log = LogMemory::new(&f.git);
        let before_refs = f.git.list_refs("refs/").unwrap();
        let before_log = log.read_valued_log().unwrap().records.len();
        let actual = join::join_on_base_with_origin_settling(
            &f.git, &log, &*f.files, top(), "join", REQUEST_REF, &base, None, &[], "actor", &Receipts(&|_| false),
        ).unwrap();
        let answer = if label == "a" {
            BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref: ZONE_REF.into(), request_tip: request })
        } else {
            BaseJoinAnswer::NothingToJoin { base }
        };
        assert_eq!(actual, Settled { answer: BaseJoinWith { answer, as_zone: vec![] }, settled: vec![] }, "{label}");
        assert_nothing_moved(&f, &log, before_refs, before_log, zone, label);
        });
        if row.is_err() { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
