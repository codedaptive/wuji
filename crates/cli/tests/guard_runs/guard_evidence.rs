// codechi:test rit
use crate::child_env_report::child_env_report;
use crate::{guard_fixture::Guard, json::check, support::write_fixture_rule};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{Oid, Op, RefMove, WUJI_OP_ENV};

const MAIN: &str = "refs/heads/main";

/// `ccwuji evidence add <name> <commit>` through the guarded repository's hooks; the record's ref.
fn record(g: &Guard, name: &str, commit: &Oid) -> String {
    let words = ["--actor", "guard-validation", "--json", "evidence", "add", name, commit.as_str()];
    check(g.ccwuji(&words), "evidence", 0, "recorded").text("ref").to_string()
}

fn open_intent(g: &Guard, op_id: &str, new: &Oid) {
    let op = Op {
        op_id: op_id.into(), key: op_id.into(), kind: "publish-origin".into(), actor: "guard-validation".into(),
        reason: "an origin move opened by the test".into(), at: 1_700_000_000,
        moves: vec![RefMove { refname: MAIN.into(), old: Some(g.f.base.clone()), new: new.clone() }],
    };
    crate::support::with_store(&g.f.common, |store| oplog::append_op_record_in(store, &oplog::intent_record(&op))).unwrap();
}

#[test]
fn guard_allows_an_origin_move_under_an_open_intent_whatever_config_or_evidence() {
    for case in ["undecodable config", "require-publish rule without evidence"] {
        let g = Guard::new();
        if case == "undecodable config" {
            std::fs::write(g.f.common.join("wuji/config.json"), b"not json").unwrap();
        } else {
            write_fixture_rule(g.f.git.repo(), &g.f.init_args, &["--require-publish", "approval"]).unwrap();
        }
        open_intent(&g, "guard-zit-forward", &g.new);
        let mut cmd = g.command(&["update-ref", MAIN, g.new.as_str(), g.f.base.as_str()]);
        cmd.env(WUJI_OP_ENV, "guard-zit-forward");
        let output = cmd.output().unwrap();
        let env = child_env_report(&cmd);
        assert_eq!(output.status.code(), Some(0), "{case}: {output:?}\n{env}");
        assert!(output.stdout.is_empty(), "{case}: {output:?}\n{env}");
        assert!(output.stderr.is_empty(), "{case}: {output:?}\n{env}");
        assert_eq!(g.f.git.read_ref(MAIN).unwrap(), Some(g.new.clone()), "{case}");
    }
}

#[test]
fn guard_refuses_moving_or_deleting_an_evidence_record_that_evidence_add_created() {
    let g = Guard::new();
    let refname = record(&g, "approval", &g.f.base);
    let held = g.f.git.read_ref(&refname).unwrap().expect("the record's ref");
    let before = g.branches();
    let refused = format!("only Wuji creates {refname}");
    g.no_move(&before, g.output(&["update-ref", &refname, g.new.as_str(), held.as_str()]), &refused);
    g.no_move(&before, g.output(&["update-ref", "-d", &refname, held.as_str()]), &refused);
    assert_eq!(g.f.git.read_ref(&refname).unwrap(), Some(held));
}
