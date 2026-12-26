use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use std::time::Duration;
use wuji_api::FoldersOps;
use wuji_types::{
    AttemptsStopped, BuildDirClone, FolderError, LockWait, Oid, ProtectedRef, RecordedBase, RemakeStopped,
    RestartZone, SetAside, SetAsideLeft, SweepEstimate, Worktree,
};

pub(crate) struct TestRow {
    pub name: &'static str,
    pub answer: Answer,
    pub call: fn(&FoldersMemory) -> String,
    pub recorded: Call,
}

fn row(name: &'static str, answer: Answer, call: fn(&FoldersMemory) -> String, recorded: Call) -> TestRow {
    TestRow { name, answer, call, recorded }
}

fn error(why: &str) -> FolderError {
    FolderError::StepRefused { why: why.into() }
}

fn oid(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).unwrap()
}

fn wait() -> LockWait<'static> {
    LockWait { bound: Duration::ZERO, notify: &|_, _| {} }
}

fn sweep() -> SweepEstimate {
    SweepEstimate { bytes: 5, reason: None }
}

fn protected() -> Vec<ProtectedRef> {
    vec![ProtectedRef { refname: "refs/heads/main".into(), by: "rule".into() }]
}

fn base() -> RecordedBase {
    RecordedBase { base: oid("a"), partners: Vec::new() }
}

fn aside() -> Vec<SetAside> {
    vec![SetAside { path: "gone".into(), file: "aside".into() }]
}

fn f() -> &'static Path {
    Path::new("f")
}

pub(crate) fn test_rows() -> Vec<TestRow> {
    vec![
        row("attempts_left", Answer::AttemptsLeft(Err(error("attempts_left"))),
            |m| format!("{:?}", m.attempts_left("api", "r1")),
            Call::AttemptsLeft { zone: "api".into(), request: "r1".into() }),
        row("clone_build_dirs",
            Answer::CloneBuildDirs(vec![BuildDirClone::Refused { dir: "t".into(), why: "clone_build_dirs".into() }]),
            |m| format!("{:?}", m.clone_build_dirs(Path::new("p"), f(), &["t".into()])),
            Call::CloneBuildDirs { parent: "p".into(), folder: "f".into(), build_dirs: vec!["t".into()] }),
        row("disk", Answer::Disk(Err(error("disk"))),
            |m| format!("{:?}", m.disk(9, 3, &["api".into()], &["x".into()], &protected())),
            Call::Disk {
                now: 9, idle_days: 3, zones: vec!["api".into()], extra_refs: vec!["x".into()], protected: protected(),
            }),
        row("drop_attempts_set_aside", Answer::DropAttemptsSetAside(Err(error("drop_attempts_set_aside"))),
            |m| format!("{:?}", m.drop_attempts_set_aside("api", "r1", &[(2, true)], "ann", wait())),
            Call::DropAttemptsSetAside {
                zone: "api".into(), request: "r1".into(), saved: vec![(2, true)], actor: "ann".into(),
            }),
        row("drop_request_set_aside", Answer::DropRequestSetAside(Err(error("drop_request_set_aside"))),
            |m| format!("{:?}", m.drop_request_set_aside(f(), true, &["b".into()], Some(4), &|_| false, "ann", wait())),
            Call::DropRequestSetAside {
                folder: "f".into(), saved: true, refused: vec!["b".into()], cap: Some(4), actor: "ann".into(),
            }),
        row("finish_set_aside",
            Answer::FinishSetAside(vec![SetAsideLeft { path: "f".into(), why: "finish_set_aside".into() }]),
            |m| format!("{:?}", m.finish_set_aside(&aside())),
            Call::FinishSetAside { set_aside: aside() }),
        row("folder_presence", Answer::FolderPresence(Err(error("folder_presence"))),
            |m| format!("{:?}", m.folder_presence(&Worktree { path: "f".into(), ..Worktree::default() })),
            Call::FolderPresence { worktree: Worktree { path: "f".into(), ..Worktree::default() } }),
        row("folder_unsaved", Answer::FolderUnsaved(Err(error("folder_unsaved"))),
            |m| format!("{:?}", m.folder_unsaved(f(), Some(6))),
            Call::FolderUnsaved { folder: "f".into(), volume: Some(6) }),
        row("force_remove_set_aside", Answer::ForceRemoveSetAside(Err(error("force_remove_set_aside"))),
            |m| format!("{:?}", m.force_remove_set_aside(f(), "ann", wait())),
            Call::ForceRemoveSetAside { folder: "f".into(), actor: "ann".into() }),
        row("keep_set_aside", Answer::KeepSetAside(Err(error("keep_set_aside"))),
            |m| format!("{:?}", m.keep_set_aside("api", "r1", 1, &[(2, true)], "ann", wait())),
            Call::KeepSetAside {
                zone: "api".into(), request: "r1".into(), k: 1, saved: vec![(2, true)], actor: "ann".into(),
            }),
        row("make_attempts_waiting",
            Answer::MakeAttemptsWaiting(Err(AttemptsStopped {
                refusal: Some(error("make_attempts_waiting")), checkouts: Vec::new(), made: 0,
            })),
            |m| format!("{:?}", m.make_attempts_waiting(
                "f".into(), 7, sweep(), "ann".into(), "api", "r1", &["src".into()], 2, wait(),
            )),
            Call::MakeAttemptsWaiting {
                path: "f".into(), floor_bytes: 7, sweep: sweep(), actor: "ann".into(), zone: "api".into(),
                request: "r1".into(), paths: vec!["src".into()], n: 2,
            }),
        row("make_checkout_folder_waiting",
            Answer::MakeCheckoutFolderWaiting(Err(error("make_checkout_folder_waiting"))),
            |m| format!("{:?}", m.make_checkout_folder_waiting(
                "f".into(), 7, sweep(), "ann".into(), "refs/heads/main", "refs/heads/fix", &["src".into()],
                &oid("c"), wait(),
            )),
            Call::MakeCheckoutFolderWaiting {
                path: "f".into(), floor_bytes: 7, sweep: sweep(), actor: "ann".into(), parent: "refs/heads/main".into(),
                branch: "refs/heads/fix".into(), paths: vec!["src".into()], start: oid("c"),
            }),
        row("make_request_folder_on_waiting",
            Answer::MakeRequestFolderOnWaiting(Err(error("make_request_folder_on_waiting"))),
            |m| format!("{:?}", m.make_request_folder_on_waiting(
                "f".into(), 7, sweep(), "ann".into(), "api", "r1", &["src".into()], &base(), wait(),
            )),
            Call::MakeRequestFolderOnWaiting {
                path: "f".into(), floor_bytes: 7, sweep: sweep(), actor: "ann".into(), zone: "api".into(),
                request: "r1".into(), paths: vec!["src".into()], base: base(),
            }),
        row("make_request_folder_waiting", Answer::MakeRequestFolderWaiting(Err(error("make_request_folder_waiting"))),
            |m| format!("{:?}", m.make_request_folder_waiting(
                "f".into(), 7, sweep(), "ann".into(), "api", "r1", &["src".into()], wait(),
            )),
            Call::MakeRequestFolderWaiting {
                path: "f".into(), floor_bytes: 7, sweep: sweep(), actor: "ann".into(), zone: "api".into(),
                request: "r1".into(), paths: vec!["src".into()],
            }),
        row("make_zone_folder_waiting", Answer::MakeZoneFolderWaiting(Err(error("make_zone_folder_waiting"))),
            |m| format!("{:?}", m.make_zone_folder_waiting(
                "f".into(), 7, sweep(), "ann".into(), "api", &["src".into()], Some(&oid("b")), wait(),
            )),
            Call::MakeZoneFolderWaiting {
                path: "f".into(), floor_bytes: 7, sweep: sweep(), actor: "ann".into(), zone: "api".into(),
                paths: vec!["src".into()], start: Some(oid("b")),
            }),
        row("move_folder_with_receipts", Answer::MoveFolderWithReceipts(Err(error("move_folder_with_receipts"))),
            |m| format!("{:?}", m.move_folder_with_receipts(
                f(), &oid("1"), &oid("2"), true, "ann", Some(&oid("3")), &|_| false, wait(),
            )),
            Call::MoveFolderWithReceipts {
                folder: "f".into(), old: oid("1"), new: oid("2"), saved: true, actor: "ann".into(),
                index_tree: Some(oid("3")),
            }),
        row("narrow_waiting", Answer::NarrowWaiting(Err(error("narrow_waiting"))),
            |m| format!("{:?}", m.narrow_waiting(f(), &["src".into()], wait())),
            Call::NarrowWaiting { folder: "f".into(), paths: vec!["src".into()] }),
        row("need_checkout_waiting", Answer::NeedCheckoutWaiting(Err(error("need_checkout_waiting"))),
            |m| format!("{:?}", m.need_checkout_waiting(f(), &["src".into()], wait())),
            Call::NeedCheckoutWaiting { folder: "f".into(), paths: vec!["src".into()] }),
        row("need_records", Answer::NeedRecords(Err(error("need_records"))),
            |m| format!("{:?}", m.need_records()),
            Call::NeedRecords),
        row("need_waiting", Answer::NeedWaiting(Err(error("need_waiting"))),
            |m| format!("{:?}", m.need_waiting(f(), &["src".into()], "ann", wait())),
            Call::NeedWaiting { folder: "f".into(), paths: vec!["src".into()], actor: "ann".into() }),
        row("read_checkout_record", Answer::ReadCheckoutRecord(Err(error("read_checkout_record"))),
            |m| format!("{:?}", m.read_checkout_record(f())),
            Call::ReadCheckoutRecord { git_dir: "f".into() }),
        row("read_folder_record",Answer::ReadFolderRecord(Err(error("read_folder_record"))),
            |m| format!("{:?}", m.read_folder_record(f())),
            Call::ReadFolderRecord { git_dir: "f".into() }),
        row("read_recorded_base", Answer::ReadRecordedBase(Err(error("read_recorded_base"))),
            |m| format!("{:?}", m.read_recorded_base(f())),
            Call::ReadRecordedBase { git_dir: "f".into() }),
        row("read_zone_merge", Answer::ReadZoneMerge(Err(error("read_zone_merge"))),
            |m| format!("{:?}", m.read_zone_merge(f())),
            Call::ReadZoneMerge { git_dir: "f".into() }),
        row("remake_orphans",
            Answer::RemakeOrphans(Err(RemakeStopped { remade: Vec::new(), error: error("remake_orphans") })),
            |m| format!("{:?}", m.remake_orphans("api", "r1", "ann", wait())),
            Call::RemakeOrphans { zone: "api".into(), request: "r1".into(), actor: "ann".into() }),
        row("remove_every_folder", Answer::RemoveEveryFolder(Err(error("remove_every_folder"))),
            |m| format!("{:?}", m.remove_every_folder("ann", wait())),
            Call::RemoveEveryFolder { actor: "ann".into() }),
        row("remove_set_aside", Answer::RemoveSetAside(Err(error("remove_set_aside"))),
            |m| format!("{:?}", m.remove_set_aside(
                f(), true, &["b".into()], Some(4), &|_| false, Some("main"), "ann", wait(),
            )),
            Call::RemoveSetAside {
                folder: "f".into(), saved: true, refused: vec!["b".into()], cap: Some(4), origin: Some("main".into()),
                actor: "ann".into(),
            }),
        row("restart_zone_waiting", Answer::RestartZoneWaiting(Err(error("restart_zone_waiting"))),
            |m| {
                let request = RestartZone {
                    zone: "api", start: &oid("1"), origin_branch: "main", paths: &["src".into()], actor: "ann",
                    key: Some("k"), protected: &protected(), receipts: &|_| false,
                };
                format!("{:?}", m.restart_zone_waiting(&request, wait()))
            },
            Call::RestartZoneWaiting {
                zone: "api".into(), start: oid("1"), origin_branch: "main".into(), paths: vec!["src".into()],
                actor: "ann".into(), key: Some("k".into()), protected: protected(),
            }),
        row("rewrite_checkout_base", Answer::RewriteCheckoutBase(Err(error("rewrite_checkout_base"))),
            |m| format!("{:?}", m.rewrite_checkout_base(f(), &oid("d"))),
            Call::RewriteCheckoutBase { folder: "f".into(), base: oid("d") }),
        row("rewrite_request_base",Answer::RewriteRequestBase(Err(error("rewrite_request_base"))),
            |m| format!("{:?}", m.rewrite_request_base(f(), &base())),
            Call::RewriteRequestBase { folder: "f".into(), base: base() }),
        row("set_zone_merge", Answer::SetZoneMerge(Err(error("set_zone_merge"))),
            |m| format!("{:?}", m.set_zone_merge(f(), Some(&base()))),
            Call::SetZoneMerge { folder: "f".into(), merge: Some(base()) }),
        row("set_zone_paths_waiting", Answer::SetZonePathsWaiting(Err(error("set_zone_paths_waiting"))),
            |m| format!("{:?}", m.set_zone_paths_waiting(f(), &["src".into()], Some(&oid("7")), wait())),
            Call::SetZonePathsWaiting { folder: "f".into(), paths: vec!["src".into()], target: Some(oid("7")) }),
        row("sweep_build", Answer::SweepBuild(Err(error("sweep_build"))),
            |m| format!("{:?}", m.sweep_build(9, 3)),
            Call::SweepBuild { now: 9, idle_days: 3 }),
        row("sweep_refs", Answer::SweepRefs(Err(error("sweep_refs"))),
            |m| format!("{:?}", m.sweep_refs("ann", &["api".into()], &["x".into()], &protected(), wait())),
            Call::SweepRefs {
                actor: "ann".into(), zones: vec!["api".into()], extra_refs: vec!["x".into()], protected: protected(),
            }),
        row("sweep_set_aside", Answer::SweepSetAside(Err(error("sweep_set_aside"))),
            |m| format!("{:?}", m.sweep_set_aside()),
            Call::SweepSetAside),
        row("uninit_folder_checks", Answer::UninitFolderChecks(Err(error("uninit_folder_checks"))),
            |m| format!("{:?}", m.uninit_folder_checks()),
            Call::UninitFolderChecks),
        row("widen_waiting", Answer::WidenWaiting(Err(error("widen_waiting"))),
            |m| format!("{:?}", m.widen_waiting(f(), &["src".into()], wait())),
            Call::WidenWaiting { folder: "f".into(), paths: vec!["src".into()] }),
    ]
}
