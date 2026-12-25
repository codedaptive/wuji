use crate::support::with_land_log;
use wuji_system::System;
use crate::land_restore::{owed_ops::{locked, raw, refs}, support::{commit, git_out, require_evidence_done, require_publish_done, Fixture, REQUIRE_NONE}};
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{
    BatchBackOutAnswer, BatchLandAnswer, ChangeId, LandError, LandingStateError, Oid, PublishAnswer, Receipts, Squash,
};
use std::{fs, path::PathBuf};

pub(super) const CID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
const INTEGRATION: &str = "refs/heads/integration";
pub(super) struct State { f: Fixture, pub(super) squash: Squash, pub(super) origin: Oid, pub(super) integration: Oid, pub(super) path: PathBuf, zone: String }
impl State {
    pub(super) fn new(zone: &str) -> Self {
        let f = Fixture::new(); let at = f.git.repo(); let base = f.git.read_ref("refs/heads/main").unwrap().unwrap();
        let base_tree = f.git.commit_info(&base).unwrap().tree;
        let source_tree = f.git.commit_info(&f.source).unwrap().tree;
        let origin = commit(at, &base_tree, std::slice::from_ref(&base), "independent origin\n");
        let message = format!("fixture squash\n\nWuji-Change-Id: {CID}\nWuji-Zone: {zone}\n");
        let squash = Squash { commit: commit(at, &source_tree, &[base], &message), change_id: ChangeId::parse(CID).unwrap(), source: f.source.clone(), requests: vec![] };
        let integration = commit(at, &source_tree, &[origin.clone(), squash.commit.clone()], &format!("land {CID} ({zone})\n"));
        assert_ne!(squash.commit, origin); assert_ne!(integration, origin); assert_ne!(integration, squash.commit);
        raw(&f, &["update-ref", "refs/heads/main", origin.as_str()]); raw(&f, &["update-ref", INTEGRATION, origin.as_str()]);
        let path = f.common.join("wuji").join("landing.json"); Self { f, squash, origin, integration, path, zone: zone.into() }
    }
    pub(super) fn text(&self, literal_json_zone: &str) -> String {
        format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"{literal_json_zone}\",\"squash\":\"{}\",\"origin_at_start\":\"{}\",\"integration\":\"{}\"}}\n",
            self.squash.commit, self.origin, self.integration)
    }
    pub(super) fn seed(&self, text: &str) {
        fs::create_dir_all(self.path.parent().unwrap()).unwrap(); fs::write(&self.path, text).unwrap();
    }
    pub(super) fn observe(&self) -> (Vec<u8>, Option<Vec<u8>>) {
        (git_out(self.f.git.repo(), &["for-each-ref", "--format=%(refname) %(objectname)"], None),
            fs::read(oplog_files::oplog_path(&self.f.common)).ok())
    }
    pub(super) fn write_via_land(&mut self) {
        let answer = locked(&self.f, || with_land_log(&self.f.git, |log| land::land_batch_checked_settling(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &System, &refs(), &self.squash, "state-rit", Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done));
        let BatchLandAnswer::Landed { integration } = answer else { panic!("expected real merge landing: {answer:?}") };
        let made = self.f.git.commit_info(&integration).unwrap();
        assert_eq!((made.tree, made.parents, made.message), (self.f.git.commit_info(&self.f.source).unwrap().tree,
            vec![self.origin.clone(), self.squash.commit.clone()], format!("land {CID} ({})\n", self.zone)));
        self.integration = integration;
        assert_eq!(self.f.git.read_ref(INTEGRATION).unwrap(), Some(self.integration.clone()));
    }
    pub(super) fn seed_for_read(&self, text: &str) {
        raw(&self.f, &["update-ref", INTEGRATION, self.integration.as_str()]); self.seed(text);
    }
    pub(super) fn assert_public_read(&self, text: &str, zone_ref: Option<&str>) {
        assert_eq!(fs::read(&self.path).unwrap(), text.as_bytes()); let before = self.observe();
        match locked(&self.f, || with_land_log(&self.f.git, |log| land::land_batch_checked_settling(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &System, &refs(), &self.squash, "state-rit", Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done)) {
            BatchLandAnswer::Landed { integration } => assert_eq!(integration, self.integration),
            other => panic!("decoded squash/integration must select repeat: {other:?}"),
        }
        let tree = self.f.git.commit_info(&self.f.source).unwrap().tree;
        let another = Squash { commit: commit(self.f.git.repo(), &tree, std::slice::from_ref(&self.squash.commit),
            &format!("another squash\n\nWuji-Change-Id: {CID}\nWuji-Zone: {}\n", self.zone)), ..self.squash.clone() }; assert_ne!(another.commit, self.squash.commit);
        assert_eq!(locked(&self.f, || with_land_log(&self.f.git, |log| land::land_batch_checked_settling(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &System, &refs(), &another, "state-rit", Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done)),
            BatchLandAnswer::ZoneInBatch { zone: self.zone.clone(), change_id: ChangeId::parse(CID).unwrap() });
        assert_eq!(self.observe(), before); assert_eq!(fs::read(&self.path).unwrap(), text.as_bytes());
        assert_eq!(locked(&self.f, || with_land_log(&self.f.git, |log| land::back_out_batch(&self.f.git, log, &System, &refs(), "state-rit"))),
            BatchBackOutAnswer::BackedOut {
                change_id: ChangeId::parse(CID).unwrap(), change_ids: vec![ChangeId::parse(CID).unwrap()],
            });
        assert_eq!(self.f.git.read_ref(INTEGRATION).unwrap(), Some(self.origin.clone())); assert!(!self.path.exists());
        if let Some(zone_ref) = zone_ref {
            self.seed(text); raw(&self.f, &["update-ref", "refs/heads/main", self.integration.as_str()]);
            raw(&self.f, &["update-ref", INTEGRATION, self.integration.as_str()]);
            raw(&self.f, &["update-ref", zone_ref, self.squash.commit.as_str()]);
            raw(&self.f, &["update-ref", "refs/wuji/squash/decoy", self.squash.commit.as_str()]);
            assert_eq!(locked(&self.f, || with_land_log(&self.f.git, |log| land::publish_with_push_judged_recorded(&self.f.git, log, None::<(&gitio::Git, &oplog::Log<'_, gitio::Git>)>, &System, &refs(), "state-rit", true, false, Some(&REQUIRE_NONE))).map(|judged| require_publish_done(judged).answer)),
                PublishAnswer::Published { origin: self.integration.clone() });
            assert_eq!(self.f.git.read_ref(zone_ref).unwrap(), None);
            assert_eq!(self.f.git.read_ref("refs/wuji/squash/decoy").unwrap(), Some(self.squash.commit.clone()));
            assert!(!self.path.exists());
            assert!(oplog::read_op_log_in(oplog_files::Files::at(&self.f.common).store()).unwrap().records.iter().all(|r| r.kind != "publish-push"));
        }
    }
    pub(super) fn refusal(&self, text: &str) -> String {
        self.seed(text); let before = self.observe();
        let outcome = locked(&self.f, || Ok::<_, LandError>(with_land_log(&self.f.git, |log| land::land_batch_checked_settling(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &System, &refs(), &self.squash, "state-rit", Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done)));
        assert_eq!(self.observe(), before); assert_eq!(fs::read(&self.path).unwrap(), text.as_bytes());
        assert!(!self.path.with_file_name("landing.json.tmp").exists());
        match outcome {
            Err(LandError::State(LandingStateError::Corrupt { path, reason })) => { assert_eq!(path, self.path); reason }
            other => panic!("expected public Corrupt for {text:?}: {other:?}"),
        }
    }
}
