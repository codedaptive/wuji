use super::caller::caller;
use super::commit::commit;
use super::git_out::git_out;
use super::support::Fixture;
use super::tree::tree;
use crate::support::{with_op_log, with_store};
use wuji_types::OpCaller;
use wuji_api::LogOps;
use std::{fs, path::PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{ApplyOutcome, JoinAnswer, JoinRunError, Oid, OpPhase, PausedJoin, RestoredJoin, ValuedRecord};

pub(super) const REQUEST: &str = "refs/heads/requests/rit";
pub(super) const ZONE: &str = "restore-rit";
pub(super) const ACTOR: &str = "restore-rit-caller";
const FILES: [&str; 5] = [
    "vendor/lib/file",
    "lib/x",
    "src/a.rs",
    "my 'odd' file.txt",
    "ok.txt",
];

pub(super) struct Scenario {
    pub f: Fixture,
    pub base: Oid,
    pub tip: Oid,
    pub zone: Oid,
    pub caller_tree: Oid,
    pub folder_tree: Oid,
}

impl Scenario {
    pub fn new(conflict: bool) -> Self {
        let f = Fixture::new();
        let base = f.git.read_ref("refs/heads/main").unwrap().unwrap();
        let tip_tree = tree(&f, &[("ok.txt", b"request\n")]);
        let tip = commit(&f, &tip_tree, &base, "request\n");
        let mut zone_changes: Vec<(&str, &[u8])> = vec![("src/a.rs", b"zone outside\n")];
        if conflict {
            zone_changes.push(("ok.txt", b"zone\n"));
        }
        let zone_tree = tree(&f, &zone_changes);
        let zone = commit(&f, &zone_tree, &base, "zone\n");
        for (name, value) in [
            (REQUEST.to_string(), &tip),
            (format!("refs/heads/zone/{ZONE}"), &zone),
        ] {
            git_out(&f, &["update-ref", &name, value.as_str()]);
        }
        let caller_tree = tree(
            &f,
            &[("ok.txt", b"resolved\n"), ("src/a.rs", b"caller outside\n")],
        );
        let folder_tree = tree(&f, &[("ok.txt", b"resolved\n")]);
        Self {
            f,
            base,
            tip,
            zone,
            caller_tree,
            folder_tree,
        }
    }

    pub fn paused() -> Self {
        let r = Self::new(true);
        assert!(
            matches!(r.join().unwrap(), JoinAnswer::Conflicted { commit, files, .. }
            if commit == r.tip && files == vec![PathBuf::from("ok.txt")])
        );
        assert_eq!(
            r.resolve().unwrap(),
            JoinAnswer::FilesWritten {
                commit: r.tip.clone(),
                files: vec![PathBuf::from("ok.txt")],
                skipped: vec![],
                gitlinks: vec![],
            }
        );
        fs::write(r.f.repo.path.join("ok.txt"), b"resolved\n").unwrap();
        fs::write(r.f.repo.path.join("src/a.rs"), b"caller outside\n").unwrap();
        r
    }

    pub fn common(&self) -> PathBuf {
        self.f.repo.path.join(".git")
    }
    pub fn state(&self) -> PathBuf {
        self.common().join("wuji-join.json")
    }
    pub fn state_bytes(&self) -> Vec<u8> {
        fs::read(self.state()).unwrap()
    }

    pub fn call<T>(
        &self,
        work: impl FnOnce(&oplog::Log<'_, gitio::Git>) -> Result<T, JoinRunError>,
    ) -> Result<T, JoinRunError> {
        caller(&self.f.git, &self.f.repo.path, work)
    }

    pub fn join(&self) -> Result<JoinAnswer, JoinRunError> {
        self.call(|_log| {
            join::join_settling(
                &self.f.git,
                _log,
                &wuji_system::System,
                &self.f.repo.path,
                ZONE,
                REQUEST,
                ACTOR,
                &wuji_types::Receipts(&|_| false),
            )
            .map(|settled| settled.answer)
        })
    }

    pub fn resolve(&self) -> Result<JoinAnswer, JoinRunError> {
        self.call(|_log| {
            join::resolve_on_base_settling(
                &self.f.git,
                _log,
                &wuji_system::System,
                &self.f.repo.path,
                &self.caller_tree,
                ACTOR,
                &wuji_types::Receipts(&|_| false),
            )
            .map(|settled| settled.answer.0)
        })
    }

    pub fn restore(&self, op: &ValuedRecord) -> Result<RestoredJoin, JoinRunError> {
        self.call(|_log| {
            join::restore_join_state(&self.f.git, &wuji_system::System, &self.f.repo.path, op)
        })
    }

    pub fn undo(&self, op: &ValuedRecord) {
        let caller = OpCaller {
            key: format!("undo:{}", op.record.op_id),
            actor: ACTOR.into(),
            reason: "undo resolve".into(),
        };
        let outcome = self
            .call(|_log| {
                with_op_log(&self.f.git, &self.common(), |log| log.undo(&[REQUEST.into()], &caller, &[]))
                    .map_err(JoinRunError::Oplog)
            })
            .unwrap();
        let ApplyOutcome::Done(record) = outcome else {
            panic!("expected completed undo: {outcome:?}")
        };
        assert_eq!(record.kind, "undo");
        assert_eq!(
            record.moves,
            vec![wuji_types::RefMove {
                refname: REQUEST.into(),
                old: Some(op.record.moves[0].new.clone()),
                new: self.tip.clone(),
            }]
        );
        assert_eq!(
            self.f.git.read_ref(REQUEST).unwrap(),
            Some(self.tip.clone())
        );
    }

    pub fn done(&self) -> ValuedRecord {
        let log = with_store(&self.common(), |store| oplog::read_valued_log_in(store)).unwrap();
        let mut records = log
            .records
            .into_iter()
            .filter(|v| v.record.kind == "join-rebase" && v.record.phase == OpPhase::Done);
        let op = records.next().expect("real join-rebase done record");
        assert!(
            records.next().is_none(),
            "setup must contain exactly one completed rebase"
        );
        op
    }

    pub fn assert_values(&self, op: &ValuedRecord, before: &[u8]) {
        let before = std::str::from_utf8(before)
            .unwrap()
            .strip_suffix('\n')
            .expect("state newline");
        let blob = |id: &Oid| {
            String::from_utf8(git_out(&self.f, &["rev-parse", &format!("{id}:ok.txt")]))
                .unwrap()
                .trim()
                .to_string()
        };
        let key = format!(
            "{}-{}-{}",
            blob(&self.base),
            blob(&self.zone),
            blob(&self.tip)
        );
        assert_eq!(
            op.values,
            vec![
                ("folder_tree".into(), self.folder_tree.to_string()),
                ("join_state".into(), before.to_string()),
                (
                    format!("resolution {key}"),
                    format!("none {}", blob(&self.folder_tree))
                ),
            ]
        );
        assert_eq!(op.record.moves.len(), 1);
        assert_eq!(op.record.moves[0].refname, REQUEST);
        assert_eq!(op.record.moves[0].old, Some(self.tip.clone()));
    }

    pub fn assert_rebased(&self, answer: JoinAnswer) -> Oid {
        let JoinAnswer::Rebased {
            request_ref,
            from,
            to,
            folder_tree,
            ..
        } = answer
        else {
            panic!("expected completed resolve: {answer:?}")
        };
        assert_eq!(request_ref, REQUEST);
        assert_eq!(from, self.tip);
        assert_eq!(folder_tree, Some(self.folder_tree.clone()));
        let info = self.f.git.commit_info(&to).unwrap();
        assert_eq!(info.parents, vec![self.zone.clone()]);
        assert_eq!(
            info.tree,
            tree(
                &self.f,
                &[("ok.txt", b"resolved\n"), ("src/a.rs", b"zone outside\n")]
            )
        );
        assert_eq!(self.f.git.read_ref(REQUEST).unwrap(), Some(to.clone()));
        assert_eq!(
            self.f
                .git
                .read_ref(&format!("refs/heads/zone/{ZONE}"))
                .unwrap(),
            Some(self.zone.clone())
        );
        assert!(!self.state().exists());
        to
    }

    pub fn restored(&self, repeated: bool) -> RestoredJoin {
        let paused = PausedJoin {
            commit: self.tip.clone(),
            request_tip: self.tip.clone(),
            files: vec![PathBuf::from("ok.txt")],
        };
        if repeated {
            RestoredJoin::AlreadyRestored {
                state: self.state(),
                paused,
            }
        } else {
            RestoredJoin::Restored {
                state: self.state(),
                paused,
            }
        }
    }

    pub fn assert_git_committer(&self, commit: &Oid) {
        let out = git_out(
            &self.f,
            &["log", "-1", "--format=%cn <%ce>", commit.as_str()],
        );
        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!(
                "{}\n",
                super::git_committer::git_committer(&self.f.repo.path)
            ),
            "committer of {commit}"
        );
    }

    pub fn observe(&self) -> Vec<Vec<u8>> {
        let mut bytes = vec![
            git_out(
                &self.f,
                &["for-each-ref", "--format=%(refname) %(objectname)"],
            ),
            git_out(&self.f, &["rev-parse", "HEAD"]),
            fs::read(self.common().join("index")).unwrap(),
            fs::read(oplog_files::oplog_path(&self.common())).unwrap_or_default(),
        ];
        bytes.extend(
            FILES
                .iter()
                .map(|name| fs::read(self.f.repo.path.join(name)).unwrap()),
        );
        bytes
    }
}
