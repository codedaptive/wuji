// codechi:test rit
use wuji_types::{FolderLeft, Oid};
use super::{uninit_findings, BranchFact, Unfinished, UninitFacts, UninitFinding, UnsavedFolder};

fn finding(check: u8, name: &str, line: &str, next: &str) -> UninitFinding {
    UninitFinding { check, name: name.into(), line: line.into(), next: next.into() }
}

fn branch(name: &str, folder: Option<&str>, kept: bool, held: bool) -> BranchFact {
    BranchFact { name: name.into(), folder: folder.map(Into::into), kept, held }
}

#[test]
fn uninit_findings_cases() {
    let rows = vec![
        (UninitFacts { unsaved: vec![
            UnsavedFolder { path: "/z".into(), zone: true },
            UnsavedFolder { path: "/r".into(), zone: false },
            UnsavedFolder { path: "/a".into(), zone: false },
        ], folders_left: vec![
            FolderLeft::Unreachable { path: "/u".into(), why: "offline".into() },
            FolderLeft::GoneSnapshot { path: "/g".into(), snapshot_ref: "refs/wuji/snap/z/r".into(), snapshot: Oid::parse("1111111111111111111111111111111111111111").unwrap() },
        ], ..Default::default() }, vec![
            finding(1, "/a", "/a has work that is not saved", "cd /a, then ccwuji save"),
            finding(1, "/g", "/g is gone, and its last snapshot refs/wuji/snap/z/r holds work its branch does not", "git branch <a name of yours> refs/wuji/snap/z/r"),
            finding(1, "/r", "/r has work that is not saved", "cd /r, then ccwuji save"),
            finding(1, "/u", "/u cannot be reached: offline", "make /u reachable again (mount its volume), then ccwuji uninit again"),
            finding(1, "/z", "/z has work that is not saved", "git -C /z stash push --include-untracked"),
        ]),
        (UninitFacts {
            requests: vec![branch("req/z/z", None, false, false), branch("req/z/a", Some("/r"), false, false), branch("req/z/kept", None, true, false), branch("req/z/held", None, false, true)],
            attempts: vec![branch("try/z/r/2", None, false, false), branch("try/z/r/1", Some("/r"), false, false)],
            zones: vec![branch("zone/z", None, false, false)],
            dropped: vec![branch("refs/wuji/dropped/z/r", None, false, false)],
            unfinished: vec![Unfinished { line: "z unfinished".into(), next: "next z".into() }, Unfinished { line: "a unfinished".into(), next: "next a".into() }],
            ..Default::default()
        }, vec![
            finding(2, "req/z/a", "req/z/a has work its zone does not hold", "cd /r, then ccwuji join"),
            finding(2, "req/z/z", "req/z/z has work its zone does not hold", "git branch <a name of yours> req/z/z"),
            finding(3, "try/z/r/1", "try/z/r/1 has work its request does not hold", "cd /r, then ccwuji folder keep 1 or ccwuji folder drop"),
            finding(3, "try/z/r/2", "try/z/r/2 has work its request does not hold", "git branch <a name of yours> try/z/r/2"),
            finding(4, "zone/z", "zone/z has joined work that origin does not hold", "squash, land and publish it, or git branch <a name of yours> zone/z"),
            finding(5, "refs/wuji/dropped/z/r", "refs/wuji/dropped/z/r keeps a dropped request's work", "git branch <a name of yours> refs/wuji/dropped/z/r, or ccwuji sweep --ref refs/wuji/dropped/z/r once you no longer want it"),
            finding(6, "a unfinished", "a unfinished", "next a"),
            finding(6, "z unfinished", "z unfinished", "next z"),
        ]),
        (UninitFacts {
            dropped: vec![branch("refs/wuji/dropped/z/r/op-1/branch", None, false, false)],
            kept_checkouts: vec![
                branch("refs/wuji/kept/fix/a/op-1/snapshot", None, false, false),
                branch("refs/wuji/kept/fix/a/op-1/branch", None, false, false),
                branch("refs/wuji/kept/held/op-2/branch", None, false, true),
            ],
            ..Default::default()
        }, vec![
            finding(5, "refs/wuji/dropped/z/r/op-1/branch", "refs/wuji/dropped/z/r/op-1/branch keeps a dropped request's work", "git branch <a name of yours> refs/wuji/dropped/z/r/op-1/branch, or ccwuji sweep --ref refs/wuji/dropped/z/r/op-1/branch once you no longer want it"),
            finding(5, "refs/wuji/kept/fix/a/op-1/branch", "refs/wuji/kept/fix/a/op-1/branch keeps a removed checkout's work", "git branch <a name of yours> refs/wuji/kept/fix/a/op-1/branch, or ccwuji sweep --ref refs/wuji/kept/fix/a/op-1/branch once you no longer want it"),
            finding(5, "refs/wuji/kept/fix/a/op-1/snapshot", "refs/wuji/kept/fix/a/op-1/snapshot keeps a removed checkout's work", "git branch <a name of yours> refs/wuji/kept/fix/a/op-1/snapshot, or ccwuji sweep --ref refs/wuji/kept/fix/a/op-1/snapshot once you no longer want it"),
        ]),
        (UninitFacts::default(), vec![]),
    ];
    for (facts, expected) in rows {
        assert_eq!(uninit_findings(&facts), expected, "{facts:?}");
    }
}
