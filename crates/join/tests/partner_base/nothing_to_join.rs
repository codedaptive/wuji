// codechi:test zit
use super::support::*;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, LogOps};
use wuji_types::{BaseJoinAnswer, BaseJoinWith, JoinAnswer, Receipts, RequestBase, Settled};

#[test]
fn partner_form_nothing_to_join_rows() {
    let mut failures = Vec::new();
    for label in ["a", "b", "b-dropped"] {
        let row = std::panic::catch_unwind(|| {
        let f = Fixture::new();
        let root = f.commit(&[("common", b"root")], None, "root");
        let zone = f.commit(&[("common", b"root"), ("zone", b"zone")], Some(&root), "zone");
        let partner_tip = f.commit(&[("common", b"root"), ("partner", b"partner")], Some(&root), "partner");
        f.update(P1_REF, &partner_tip);
        let base = f.merge(&zone, &[partner("p1", &partner_tip)]);
        let tree = f.git.commit_info(&base.base).unwrap().tree;
        let request = f.commit_tree(&tree, &[base.base.clone()], "empty", &super::commit_tree::committer());
        let zone_tip = match label {
            "a" => f.commit(&[("later", b"zone")], Some(&request), "zone after request"),
            "b-dropped" => f.commit_tree(&tree, &[zone.clone(), partner_tip.clone()], "zone includes partner", &super::commit_tree::committer()),
            _ => zone,
        };
        f.place(&zone_tip, &request);
        f.update("refs/wuji/snap/keep", &root);
        let log = LogMemory::new(&f.git);
        let before_refs = f.refs();
        let before_log = log.read_valued_log().unwrap().records.len();
        let actual = join::join_on_base_with_origin_settling(
            &f.git, &log, &*f.files, top(), ZONE, REQUEST_REF, &base, None, &[], ACTOR, &Receipts(&|_| false),
        ).unwrap();
        let answer = if label == "a" {
            BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref: ZONE_REF.into(), request_tip: request })
        } else {
            BaseJoinAnswer::NothingToJoin { base }
        };
        assert_eq!(actual, Settled { answer: BaseJoinWith { answer, as_zone: vec![] }, settled: vec![] }, "{label}");
        assert_nothing_moved(&f, &log, before_refs, before_log, root, label);
        });
        if row.is_err() { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn partner_free_form_nothing_to_join_rows() {
    let mut failures = Vec::new();
    for label in ["a", "c-still", "c-moved"] {
        let row = std::panic::catch_unwind(|| {
        let f = Fixture::new();
        let zone = f.commit(&[("file", b"zone")], None, "zone");
        let request = f.commit(&[("file", b"zone")], Some(&zone), "empty");
        let zone_tip = match label {
            "a" => f.commit(&[("file", b"advanced")], Some(&request), "zone after request"),
            "c-moved" => f.commit(&[("file", b"advanced")], Some(&zone), "zone advanced"),
            _ => zone.clone(),
        };
        f.place(&zone_tip, &request);
        f.update("refs/wuji/snap/keep", &zone);
        let base = RequestBase { base: zone.clone(), partners: vec![] };
        let log = LogMemory::new(&f.git);
        let before_refs = f.refs();
        let before_log = log.read_valued_log().unwrap().records.len();
        let actual = join::join_on_base_with_origin_settling(
            &f.git, &log, &*f.files, top(), ZONE, REQUEST_REF, &base, None, &[], ACTOR, &Receipts(&|_: &Path| false),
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
