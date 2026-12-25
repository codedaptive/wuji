// codechi:test zut

use crate::join_state::JoinState;
use crate::resolve_partner_merge::resolve_partner_merge;
use crate::{Partner, RequestBase, ResolvedBase};
use git_memory::GitMemory;
use system_memory::Memory;
use wuji_types::{Oid, Receipts, Settled};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn on_p1(base: &str, tip: &str) -> RequestBase {
    RequestBase { base: oid(base), partners: vec![Partner { zone: "p1".to_string(), request: None, tip: oid(tip) }] }
}

fn state(base: Option<RequestBase>, base_before: Option<RequestBase>) -> JoinState {
    JoinState {
        request_ref: "refs/heads/request/r1".to_string(),
        request_tip: oid("1111111111111111111111111111111111111111"),
        onto: oid("2222222222222222222222222222222222222222"),
        replayed_tip: oid("3333333333333333333333333333333333333333"),
        commit: oid("4444444444444444444444444444444444444444"),
        tree: oid("5555555555555555555555555555555555555555"),
        remaining: Vec::new(),
        files: Vec::new(),
        all_files: Vec::new(),
        files_written: true,
        rebased_to: None,
        folder_tree: None,
        base,
        base_before,
        resolutions: Vec::new(),
    }
}

#[test]
fn resolve_partner_merge_makes_no_merge_outside_the_unchanged_case() {
    let to = oid("9999999999999999999999999999999999999999");
    let moved = on_p1("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let older = on_p1("cccccccccccccccccccccccccccccccccccccccc", "dddddddddddddddddddddddddddddddddddddddd");
    let onto = RequestBase { base: oid("2222222222222222222222222222222222222222"), partners: vec![] };
    for (case, paused, base) in [
        ("plain", state(None, None), onto),
        ("moved", state(Some(moved.clone()), Some(older)), moved),
    ] {
        let answer =
            resolve_partner_merge(&GitMemory::new("repo"), &Memory::new(), &paused, &to, &Receipts(&|_| false));
        let expected = Settled { answer: (to.clone(), ResolvedBase { base, left_partners: vec![] }), settled: vec![] };
        assert_eq!(answer.unwrap(), expected, "{case}");
    }
}
