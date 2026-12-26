// codechi:test zut
use crate::test_git::{commit::commit, none::none, oid::oid, set_ref::set_ref, test_git};
use crate::{JoinCall, JoinMemory, JoinMemoryAnswer as Answer};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use wuji_api::JoinOps;
use wuji_types::{
    AbsorbAnswer, BaseJoinAnswer, BaseJoinWith, ContinueLine, JoinAnswer, JoinError, Joining, MappedCommit, MappedReplay, MarkedFile,
    MergeTreeOutcome, Oid, OpPhase, OpRecord, OpenRequest, OverlapPair, Partner, PartnerMerge, PartnerName, PartnerSide,
    PausedJoin, Receipts, ReleaseAnswer, ReplayResult, RequestBase, ResolutionsPutBack, ResolvedBase, RestoredJoin,
    Settled, ValuedRecord,
};

const TOPIC: &str = "refs/heads/topic";
const REQUEST: &str = "refs/heads/request";

fn mapped(source: &Oid, replayed: &Oid) -> Settled<MappedReplay> {
    let mapped = vec![MappedCommit { source: source.clone(), replayed: replayed.clone() }];
    Settled { answer: MappedReplay { result: ReplayResult::Clean(replayed.clone()), mapped }, settled: vec!["s.txt".into()] }
}

#[test]
fn replay_mapped() {
    let (git, r) = (test_git(), Receipts(&none));
    let (onto, base, tip) = (commit(&git, "onto.txt"), commit(&git, "base.txt"), commit(&git, "tip.txt"));
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ReplayMapped(Ok(mapped(&base, &oid("a")))));
    set_ref(&git, TOPIC, &tip);
    assert_eq!(join.replay_mapped(&base, TOPIC, &onto, &r), Ok(mapped(&base, &oid("a"))));
}

#[test]
fn replay_mapped_by_id() {
    let (git, r) = (test_git(), Receipts(&none));
    let (onto, base, tip) = (commit(&git, "onto.txt"), commit(&git, "base.txt"), commit(&git, "tip.txt"));
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ReplayMappedById(Ok(mapped(&tip, &oid("b")))));
    assert_eq!(join.replay_mapped_by_id(&base, &tip, &onto, &r), Ok(mapped(&tip, &oid("b"))));
}

#[test]
fn replay_mapped_continued() {
    let (git, r) = (test_git(), Receipts(&none));
    let onto = commit(&git, "onto.txt");
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ReplayMappedContinued(Ok(mapped(&oid("4"), &oid("c")))));
    let call = |onto: &Oid| join.replay_mapped_continued(onto, &oid("4"), &oid("5"), &oid("6"), &[], &r);
    assert_eq!(call(&oid("1")), Err(JoinError::OntoMissing(oid("1"))), "onto_missing");
    assert_eq!(call(&onto), Ok(mapped(&oid("4"), &oid("c"))), "answer_set");
}

#[test]
fn continue_line() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let answer = ContinueLine { replay: vec![oid("2")], not_replayed: vec![oid("3")] };
    join.set_answer(Answer::ContinueLine(Ok(answer.clone())));
    assert_eq!(join.continue_line(&oid("1"), &[oid("3"), oid("2")], &oid("4")), Ok(answer));
    assert_eq!(join.calls(), [JoinCall::ContinueLine {
        commit: oid("1"), remaining: vec![oid("3"), oid("2")], tip: oid("4"),
    }]);
}

#[test]
fn settle_receipts() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let as_given = Settled { answer: MergeTreeOutcome::Clean(oid("a")), settled: vec![] };
    assert_eq!(join.settle_receipts(&oid("1"), MergeTreeOutcome::Clean(oid("a")), &r), Ok(as_given), "clean");
    let settled = Settled { answer: MergeTreeOutcome::Clean(oid("e")), settled: vec![PathBuf::from("c.txt")] };
    join.set_answer(Answer::SettleReceipts(Ok(settled.clone())));
    let conflicted = MergeTreeOutcome::Conflicted { tree: oid("d"), files: vec!["c.txt".into()] };
    assert_eq!(join.settle_receipts(&oid("1"), conflicted, &r), Ok(settled), "conflicted");
}

#[test]
fn answered_only_from_what_the_test_set() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let marked = vec![MarkedFile { path: "m.txt".into(), lines: vec![3, 7] }];
    let written = (vec![PathBuf::from("a")], vec![PathBuf::from("b")], vec![PathBuf::from("c")]);
    join.set_answer(Answer::ResolvedCommitOf(Ok(oid("7"))));
    join.set_answer(Answer::ReplayRangeStartWithOrigin(Ok(Some(oid("8")))));
    join.set_answer(Answer::ReadMarkedFiles(Ok(marked.clone())));
    join.set_answer(Answer::WriteConflictedFiles(Ok(written.clone())));
    assert_eq!(join.resolved_commit_of(&oid("1"), &oid("2"), &oid("3")), Ok(oid("7")), "resolved_commit_of");
    assert_eq!(join.replay_range_start_with_origin(&oid("1"), None, &oid("2"), None), Ok(Some(oid("8"))), "range_start");
    assert_eq!(join.read_marked_files(Path::new("f"), &[]).unwrap(), marked, "read_marked_files");
    assert_eq!(join.write_conflicted_files(Path::new("f"), &oid("1"), vec![]).unwrap(), written, "write_conflicted_files");
}

#[test]
#[should_panic(expected = "JoinMemory: no answer set for read_marked_files")]
fn another_methods_answer_does_not_answer() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ResolvedCommitOf(Ok(oid("b"))));
    drop(join.read_marked_files(Path::new("f"), &[]));
}

fn panic_message(call: &dyn Fn()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(call)).unwrap_err();
    payload.downcast_ref::<String>().cloned().unwrap_or_default()
}

struct Row<'a> {
    name: &'static str,
    expected: &'static str,
    call: &'a dyn Fn(),
}

#[test]
fn no_answer_left_panics_naming_the_method() {
    let (git, r) = (test_git(), Receipts(&none));
    let (onto, base, tip) = (commit(&git, "onto.txt"), commit(&git, "base.txt"), commit(&git, "tip.txt"));
    set_ref(&git, TOPIC, &tip);
    let join = JoinMemory::new(&git);
    let f = Path::new("f");
    let rows = [
        Row {
            name: "replay_mapped",
            expected: "JoinMemory: no answer set for replay_mapped",
            call: &|| drop(join.replay_mapped(&base, TOPIC, &onto, &r)),
        },
        Row {
            name: "replay_mapped_by_id",
            expected: "JoinMemory: no answer set for replay_mapped_by_id",
            call: &|| drop(join.replay_mapped_by_id(&base, &tip, &onto, &r)),
        },
        Row {
            name: "replay_mapped_continued",
            expected: "JoinMemory: no answer set for replay_mapped_continued",
            call: &|| drop(join.replay_mapped_continued(&onto, &tip, &tip, &tip, &[], &r)),
        },
        Row {
            name: "continue_line",
            expected: "JoinMemory: no answer set for continue_line",
            call: &|| drop(join.continue_line(&tip, &[], &tip)),
        },
        Row {
            name: "resolved_commit_of",
            expected: "JoinMemory: no answer set for resolved_commit_of",
            call: &|| drop(join.resolved_commit_of(&tip, &tip, &tip)),
        },
        Row {
            name: "replay_range_start_with_origin",
            expected: "JoinMemory: no answer set for replay_range_start_with_origin",
            call: &|| drop(join.replay_range_start_with_origin(&tip, None, &tip, None)),
        },
        Row {
            name: "settle_receipts",
            expected: "JoinMemory: no answer set for settle_receipts",
            call: &|| {
                drop(join.settle_receipts(&onto, MergeTreeOutcome::Conflicted { tree: tip.clone(), files: vec![] }, &r))
            },
        },
        Row {
            name: "read_marked_files",
            expected: "JoinMemory: no answer set for read_marked_files",
            call: &|| drop(join.read_marked_files(f, &[])),
        },
        Row {
            name: "write_conflicted_files",
            expected: "JoinMemory: no answer set for write_conflicted_files",
            call: &|| drop(join.write_conflicted_files(f, &tip, vec![])),
        },
        Row {
            name: "join_checkout",
            expected: "JoinMemory: no answer set for join_checkout",
            call: &|| drop(join.join_checkout(f, "refs/heads/parent", "refs/heads/checkout", &tip, "bob", &r)),
        },
    ];
    for Row { name, expected, call } in rows {
        assert_eq!(panic_message(call), expected, "{name}");
    }
}

fn op(op_id: &str) -> ValuedRecord {
    let record = OpRecord {
        op_id: op_id.into(), key: "k".into(), kind: "join".into(), actor: "bob".into(), reason: "r".into(), at: 1,
        phase: OpPhase::Done, moves: vec![], result: None,
    };
    ValuedRecord { record, values: vec![("state".into(), "s".into())] }
}

fn base_on(partner_zone: &str) -> RequestBase {
    let partner = Partner { zone: partner_zone.into(), request: None, tip: oid("2") };
    RequestBase { base: oid("1"), partners: vec![partner] }
}

fn name(zone: &str) -> PartnerName {
    PartnerName { zone: zone.into(), request: Some("wo".into()) }
}

fn open(name: &str) -> OpenRequest {
    OpenRequest { name: name.into(), base: oid("1"), tip: oid("2") }
}

fn pair(path: &str) -> Vec<OverlapPair> {
    vec![OverlapPair { first: "a".into(), second: "b".into(), paths: vec![path.into()] }]
}

fn paused(file: &str) -> PausedJoin {
    PausedJoin { commit: oid("7"), request_tip: oid("8"), files: vec![file.into()] }
}

#[test]
fn absorb() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::Absorb(Ok(AbsorbAnswer::OwnMerge { commit: oid("9") })));
    let answer = join.absorb("land", REQUEST, &oid("1"), &oid("2"), &["p.txt".to_string()], "bob").unwrap();
    assert_eq!(answer, AbsorbAnswer::OwnMerge { commit: oid("9") });
    let expected = JoinCall::Absorb {
        zone: "land".into(), request_ref: "refs/heads/request".into(), base: oid("1"), tree: oid("2"),
        paths: vec!["p.txt".into()], actor: "bob".into(),
    };
    assert_eq!(join.calls(), [expected]);
}

#[test]
fn absorb_checkout() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::AbsorbCheckout(Ok(AbsorbAnswer::OwnMerge { commit: oid("9") })));
    let answer = join
        .absorb_checkout("refs/heads/topic", "refs/heads/topic-fix", &oid("1"), &oid("2"), &["p.txt".to_string()], "bob")
        .unwrap();
    assert_eq!(answer, AbsorbAnswer::OwnMerge { commit: oid("9") });
    let expected = JoinCall::AbsorbCheckout {
        parent_ref: "refs/heads/topic".into(), branch_ref: "refs/heads/topic-fix".into(), base: oid("1"),
        tree: oid("2"), paths: vec!["p.txt".into()], actor: "bob".into(),
    };
    assert_eq!(join.calls(), [expected]);
}

#[test]
fn check_restore_join_state() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::CheckRestoreJoinState(Ok(())));
    join.check_restore_join_state(Path::new("folder"), &op("op-1")).unwrap();
    assert_eq!(join.calls(), [JoinCall::CheckRestoreJoinState { folder: "folder".into(), op: op("op-1") }]);
}

#[test]
fn join_on_base_with_origin() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let rows = [
        ("partners-conflicted", BaseJoinAnswer::PartnersConflicted { zone: "land".into(), files: vec!["c.txt".into()] }),
        ("nothing-to-join", BaseJoinAnswer::NothingToJoin { base: base_on("land") }),
    ];
    let mut expected = Vec::new();
    for (label, answer) in rows {
        let joined = Settled { answer: BaseJoinWith { answer, as_zone: vec![] }, settled: vec![PathBuf::from("s.txt")] };
        join.set_answer(Answer::JoinOnBaseWithOrigin(Ok(joined.clone())));
        let answered = join
            .join_on_base_with_origin(Path::new("folder"), "join", REQUEST, &base_on("land"), Some(&oid("3")), &[name("land")], "bob", &r)
            .unwrap();
        assert_eq!(answered, joined, "{label}");
        expected.push(JoinCall::JoinOnBaseWithOrigin {
            folder: "folder".into(), zone: "join".into(), request_ref: "refs/heads/request".into(), base: base_on("land"),
            origin_tip: Some(oid("3")), names: vec![name("land")], actor: "bob".into(),
        });
        assert_eq!(join.calls(), expected, "{label}");
    }
}

#[test]
fn join_checkout() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let rows = [
        ("rebased", BaseJoinAnswer::Rebased {
            request_ref: "refs/heads/checkout".into(), from: oid("4"), to: oid("5"),
            base: RequestBase { base: oid("6"), partners: vec![] },
        }),
        ("nothing-to-join", BaseJoinAnswer::NothingToJoin { base: RequestBase { base: oid("1"), partners: vec![] } }),
    ];
    let mut expected = Vec::new();
    for (label, answer) in rows {
        let joined = Settled { answer, settled: vec![PathBuf::from("s.txt")] };
        join.set_answer(Answer::JoinCheckout(Ok(joined.clone())));
        let answered = join
            .join_checkout(Path::new("folder"), "refs/heads/parent", "refs/heads/checkout", &oid("1"), "bob", &r)
            .unwrap();
        assert_eq!(answered, joined, "{label}");
        expected.push(JoinCall::JoinCheckout {
            folder: "folder".into(), parent_ref: "refs/heads/parent".into(), branch_ref: "refs/heads/checkout".into(),
            base: oid("1"), actor: "bob".into(),
        });
        assert_eq!(join.calls(), expected, "{label}");
    }
}

#[test]
fn make_partner_merge() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let merged = Settled { answer: PartnerMerge::Merged(base_on("land")), settled: vec![PathBuf::from("s.txt")] };
    let conflicted = PartnerMerge::Conflicted { zone: "land".into(), files: vec!["c.txt".into()] };
    let conflicted = Settled { answer: conflicted, settled: vec![] };
    let partner = Partner { zone: "land".into(), request: Some("wo".into()), tip: oid("4") };
    let rows = [("partners", vec![partner], merged), ("no_partners", vec![], conflicted)];
    for (label, partners, set) in rows {
        join.set_answer(Answer::MakePartnerMerge(Ok(set.clone())));
        assert_eq!(join.make_partner_merge(&oid("3"), &partners, &r), Ok(set), "{label}");
        let expected = JoinCall::MakePartnerMerge { zone_tip: oid("3"), partners };
        assert_eq!(join.calls().last(), Some(&expected), "{label}");
    }
}

#[test]
fn overlap() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::OverlapFor(Ok(pair("other.txt"))));
    join.set_answer(Answer::Overlap(Ok(pair("o.txt"))));
    assert_eq!(join.overlap(&[open("a"), open("b")]), Ok(pair("o.txt")));
    assert_eq!(join.calls(), [JoinCall::Overlap { requests: vec![open("a"), open("b")] }]);
}

#[test]
fn overlap_for() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::Overlap(Ok(pair("other.txt"))));
    join.set_answer(Answer::OverlapFor(Ok(pair("o.txt"))));
    assert_eq!(join.overlap_for(&[open("a"), open("b")], "b"), Ok(pair("o.txt")));
    let expected = JoinCall::OverlapFor { requests: vec![open("a"), open("b")], name: "b".into() };
    assert_eq!(join.calls(), [expected]);
}

#[test]
fn cut_partner_side() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let side = PartnerSide { tip: oid("5"), as_zone: Some("why".into()) };
    let rows = [("pin_not_an_oid", Some("not-an-oid"), Some(side)), ("no_pin", None, None)];
    for (label, pin, set) in rows {
        join.set_answer(Answer::CutPartnerSide(Ok(set.clone())));
        assert_eq!(join.cut_partner_side(&name("land"), pin).unwrap(), set, "{label}");
    }
    let expected = [
        JoinCall::CutPartnerSide { name: name("land"), pin: Some("not-an-oid".into()) },
        JoinCall::CutPartnerSide { name: name("land"), pin: None },
    ];
    assert_eq!(join.calls(), expected);
}

#[test]
fn partner_side() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let side = PartnerSide { tip: oid("5"), as_zone: None };
    let joining = Joining { zone: "join".into(), request: "wo".into(), zone_tip: oid("6") };
    join.set_answer(Answer::PartnerSide(Ok(side.clone())));
    assert_eq!(join.partner_side(&name("land"), Some(&joining)).unwrap(), side);
    assert_eq!(join.calls(), [JoinCall::PartnerSide { partner: name("land"), joining: Some(joining) }]);
}

#[test]
fn paused_join() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::PausedJoin(Ok(Some(paused("c.txt")))));
    assert_eq!(join.paused_join(Path::new("git-dir")).unwrap(), Some(paused("c.txt")));
    assert_eq!(join.calls(), [JoinCall::PausedJoin { git_dir: "git-dir".into() }]);
}

#[test]
fn put_back_resolutions() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let put_back = ResolutionsPutBack { put_back: vec!["p".into()], kept: vec!["k".into()] };
    join.set_answer(Answer::PutBackResolutions(Ok(put_back.clone())));
    assert_eq!(join.put_back_resolutions(&op("op-2")).unwrap(), put_back);
    assert_eq!(join.calls(), [JoinCall::PutBackResolutions { op: op("op-2") }]);
}

#[test]
fn release_partners() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let released = ReleaseAnswer::Released { from: oid("3"), to: oid("4"), base: base_on("folders") };
    let released = Settled { answer: released, settled: vec![PathBuf::from("s.txt")] };
    join.set_answer(Answer::ReleasePartners(Ok(released.clone())));
    assert_eq!(join.release_partners(REQUEST, &base_on("land"), "bob", &r).unwrap(), released);
    let expected = JoinCall::ReleasePartners {
        request_ref: "refs/heads/request".into(), base: base_on("land"), actor: "bob".into(),
    };
    assert_eq!(join.calls(), [expected]);
}

#[test]
fn resolve_on_base() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let joined = JoinAnswer::Joined { zone_ref: "refs/heads/zone".into(), request_tip: oid("5") };
    let base = ResolvedBase { base: base_on("land"), left_partners: vec![] };
    let resolved = Settled { answer: (joined, Some(base)), settled: vec![PathBuf::from("s.txt")] };
    join.set_answer(Answer::ResolveOnBase(Ok(resolved.clone())));
    assert_eq!(join.resolve_on_base(Path::new("folder"), &oid("2"), "bob", &r).unwrap(), resolved);
    let expected = JoinCall::ResolveOnBase { folder: "folder".into(), tree: oid("2"), actor: "bob".into() };
    assert_eq!(join.calls(), [expected]);
}

#[test]
fn restore_join_state() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let restored = RestoredJoin::Restored { state: "state".into(), paused: paused("c.txt") };
    join.set_answer(Answer::RestoreJoinState(Ok(restored.clone())));
    assert_eq!(join.restore_join_state(Path::new("folder"), &op("op-3")).unwrap(), restored);
    assert_eq!(join.calls(), [JoinCall::RestoreJoinState { folder: "folder".into(), op: op("op-3") }]);
}
