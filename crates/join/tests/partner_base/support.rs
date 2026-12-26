use crate::commit_tree::committer;
use git_memory::GitMemory;
use wuji_types::{
    BaseJoinAnswer, BaseJoinWith, JoinAnswer, Partner, PartnerMerge, PartnerName, ReleaseAnswer, RequestBase,
    ResolvedBase, OpPhase, Oid, RefUpdate, UpdateRefsOutcome, ValuedRecord, Receipts,
};
use oplog_memory::LogMemory;
use std::{path::Path, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo, LogOps};

pub const ZONE: &str = "zit-zone";
pub const ZONE_REF: &str = "refs/heads/zone/zit-zone";
pub const P1_REF: &str = "refs/heads/zone/p1";
pub const P2_REF: &str = "refs/heads/zone/p2";
pub const REQUEST_REF: &str = "refs/heads/request/zit";
pub const REAL_REQUEST_REF: &str = "refs/heads/req/zit-zone/zit";
pub const ACTOR: &str = "partner-base-caller";
pub const OWN_MESSAGE: &str = "own\n\nWuji-Request: zit\nWuji-Zone: zit-zone\n";

pub type Log<'a> = LogMemory<'a, GitMemory>;

pub fn assert_nothing_moved(f: &Fixture, log: &Log<'_>, refs: Vec<(Oid, String)>, count: usize, snap: Oid, label: &str) {
    assert_eq!(f.refs(), refs, "{label}");
    assert_eq!(log.read_valued_log().unwrap().records.len(), count, "{label}");
    assert!(!f.state_exists(), "{label}");
    assert_eq!(f.git.read_ref("refs/wuji/snap/keep").unwrap(), Some(snap), "{label}");
}

pub fn top() -> &'static Path {
    Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}

pub struct Fixture {
    pub git: GitMemory,
    pub files: Arc<Memory>,
}

impl Fixture {
    pub fn new() -> Self {
        let files = Arc::new(Memory::new());
        files.create_dir_all(top()).unwrap();
        Self { git: GitMemory::new(top()).with_files(files.clone()), files }
    }

    pub fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<(String, Oid)> =
            files.iter().map(|(path, bytes)| (path.to_string(), self.git.write_blob(bytes).unwrap())).collect();
        self.git.tree_of_files(&blobs).unwrap()
    }

    pub fn commit(&self, files: &[(&str, &[u8])], parent: Option<&Oid>, message: &str) -> Oid {
        let parents: Vec<Oid> = parent.into_iter().cloned().collect();
        self.commit_tree(&self.tree(files), &parents, message, &committer())
    }

    pub fn update(&self, name: &str, id: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        let update = RefUpdate { refname: name.into(), old, new: id.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn place(&self, zone: &Oid, request: &Oid) {
        self.update(ZONE_REF, zone);
        self.update(REQUEST_REF, request);
    }

    pub fn place_real(&self, zone: &Oid, request: &Oid) {
        self.update(ZONE_REF, zone);
        self.update(REAL_REQUEST_REF, request);
    }

    pub fn refs(&self) -> Vec<(Oid, String)> {
        self.git.list_refs("refs/").unwrap()
    }

    pub fn header(&self, commit: &Oid, field: &str) -> Option<String> {
        let bytes = self.git.object_bytes(std::slice::from_ref(commit)).unwrap().remove(0);
        let text = String::from_utf8(bytes).unwrap();
        text.lines().take_while(|line| !line.is_empty()).find_map(|line| line.strip_prefix(field)).map(str::to_owned)
    }

    pub fn state_exists(&self) -> bool {
        let state = self.git.git_dir(top()).unwrap().join("wuji-join.json");
        self.files.read(&state).unwrap().is_some()
    }

    pub fn write_folder_file(&self, name: &str, bytes: &[u8]) {
        self.files.write_whole(&top().join(name), bytes).unwrap();
    }

    pub fn join_with(&self, log: &Log<'_>, base: &RequestBase, names: &[PartnerName]) -> BaseJoinWith {
        join::join_on_base_with_origin_settling(
            &self.git, log, &*self.files, top(), ZONE, REAL_REQUEST_REF, base, None, names, ACTOR,
            &Receipts(&|_: &Path| false),
        )
        .unwrap()
        .answer
    }

    pub fn release(&self, log: &Log<'_>, base: &RequestBase) -> ReleaseAnswer {
        join::release_partners_settling(
            &self.git, log, &*self.files, REAL_REQUEST_REF, base, ACTOR, &Receipts(&|_: &Path| false),
        )
        .unwrap()
        .answer
    }

    pub fn resolve(&self, log: &Log<'_>, tree: &Oid) -> (JoinAnswer, Option<ResolvedBase>) {
        join::resolve_on_base_settling(&self.git, log, &*self.files, top(), tree, ACTOR, &Receipts(&|_: &Path| false))
            .unwrap()
            .answer
    }

    pub fn join(&self, log: &Log<'_>, base: &RequestBase) -> BaseJoinAnswer {
        self.join_origin(log, base, None)
    }

    pub fn join_origin(&self, log: &Log<'_>, base: &RequestBase, origin: Option<&Oid>) -> BaseJoinAnswer {
        join::join_on_base_with_origin_settling(
            &self.git, log, &*self.files, top(), ZONE, REQUEST_REF, base, origin, &[], ACTOR,
            &Receipts(&|_: &Path| false),
        )
        .unwrap()
        .answer
        .answer
    }

    pub fn join_plain(&self, log: &Log<'_>) -> JoinAnswer {
        join::join_settling(&self.git, log, &*self.files, top(), ZONE, REQUEST_REF, ACTOR, &Receipts(&|_: &Path| false))
            .unwrap()
            .answer
    }

    pub fn merge(&self, zone: &Oid, partners: &[Partner]) -> RequestBase {
        match join::make_partner_merge_settling(&self.git, zone, partners, &Receipts(&|_: &Path| false)).unwrap().answer {
            PartnerMerge::Merged(base) => base,
            other => panic!("expected merge: {other:?}"),
        }
    }

    pub fn merged_base(&self, tree: &Oid, zone: &Oid, partners: &[Partner]) -> RequestBase {
        let lines: String = partners.iter().map(|partner| format!("partner {} {}\n", partner.zone, partner.tip)).collect();
        let message = format!("wuji partner merge onto {zone}\n\n{lines}");
        let parents: Vec<Oid> = std::iter::once(zone.clone()).chain(partners.iter().map(|partner| partner.tip.clone())).collect();
        let author = self.git.commit_info(zone).unwrap().author;
        let base = self.git.commit_tree(tree, &parents, &message, Some(&author), Some(&author)).unwrap();
        RequestBase { base, partners: partners.to_vec() }
    }
}

pub fn done(log: &Log<'_>, kind: &str) -> ValuedRecord {
    log.read_valued_log()
        .unwrap()
        .records
        .into_iter()
        .rev()
        .find(|op| op.record.kind == kind && op.record.phase == OpPhase::Done)
        .unwrap()
}

pub fn partner(zone: &str, tip: &Oid) -> Partner {
    Partner { zone: zone.into(), request: None, tip: tip.clone() }
}

pub fn request_partner_ref(zone: &str, request: &str) -> String {
    format!("refs/heads/req/{zone}/{request}")
}

pub struct Scenario {
    pub f: Fixture,
    pub zone: Oid,
    pub p1: Oid,
    pub base: RequestBase,
    pub request: Oid,
}

impl Scenario {
    pub fn two_partners() -> (Self, Oid) {
        let f = Fixture::new();
        let root = f.commit(&[("shared", b"base\n")], None, "root\n");
        let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
        let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n")], Some(&root), "partner\n");
        let p2 = f.commit(&[("shared", b"base\n"), ("two", b"p2\n")], Some(&root), "partner two\n");
        f.update(P1_REF, &p1);
        f.update(P2_REF, &p2);
        let base = f.merge(&zone, &[partner("p1", &p1), partner("p2", &p2)]);
        let request = f.commit(
            &[("shared", b"base\n"), ("zone", b"own\n"), ("partner", b"p1\n"), ("two", b"p2\n")],
            Some(&base.base), "own\n",
        );
        f.place(&zone, &request);
        (Self { f, zone, p1, base, request }, p2)
    }

    pub fn new(conflict_own: bool) -> Self {
        let f = Fixture::new();
        let root = f.commit(&[("shared", b"base\n")], None, "root\n");
        let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
        let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"p1\n")], Some(&root), "partner\n");
        f.update(P1_REF, &p1);
        let base = f.merge(&zone, &[partner("p1", &p1)]);
        let shared: &[u8] = if conflict_own { b"request\n" } else { b"base\n" };
        let request = f.commit(&[("shared", shared), ("zone", b"own\n"), ("partner", b"p1\n")], Some(&base.base), "own\n");
        f.place(&zone, &request);
        Self { f, zone, p1, base, request }
    }
}
