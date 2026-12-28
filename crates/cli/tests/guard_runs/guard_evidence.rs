// codechi:test rit
use crate::child_env_report::child_env_report;
use crate::guard_fixture::Guard;
use wuji_api::GitRefs;
use wuji_types::{Oid, Op, RefMove, WUJI_OP_ENV};

const MAIN: &str = "refs/heads/main";
const EVIDENCE: &str = "refs/wuji/evidence/approval";

fn open_intent(g: &Guard, op_id: &str, refname: &str, old: Option<Oid>, new: &Oid) {
    let op = Op {
        op_id: op_id.into(), key: op_id.into(), kind: "publish-origin".into(), actor: "guard-validation".into(),
        reason: "guard validation".into(), at: 1_700_000_000,
        moves: vec![RefMove { refname: refname.into(), old, new: new.clone() }],
    };
    crate::support::with_store(&g.f.common, |store| oplog::append_op_record_in(store, &oplog::intent_record(&op))).unwrap();
}

#[test]
fn guard_allows_an_origin_move_under_an_open_intent_whatever_config_or_evidence() {
    for case in ["undecodable config", "held evidence"] {
        let g = Guard::new();
        if case == "undecodable config" {
            std::fs::write(g.f.common.join("wuji/config.json"), b"not json").unwrap();
        } else {
            let path = g.f.common.join("wuji/config.json");
            let mut config: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            config["evidence"] = serde_json::json!({"publish":["approval"]});
            std::fs::write(path, serde_json::to_vec(&config).unwrap()).unwrap();
        }
        open_intent(&g, "guard-zit-forward", MAIN, Some(g.f.base.clone()), &g.new);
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
fn guard_refuses_moving_or_deleting_an_evidence_record() {
    let g = Guard::new();
    let path = g.f.common.join(EVIDENCE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("{}\n", g.f.base)).unwrap();
    let before = g.branches();
    let refused = format!("{EVIDENCE} is an evidence record; it is never created, moved or deleted");
    g.no_move(&before, g.output(&["update-ref", EVIDENCE, g.new.as_str(), g.f.base.as_str()]), &refused);
    g.no_move(&before, g.output(&["update-ref", "-d", EVIDENCE, g.f.base.as_str()]), &refused);
    assert_eq!(g.f.git.read_ref(EVIDENCE).unwrap(), Some(g.f.base.clone()));
}

#[test]
fn guard_refuses_creating_an_evidence_record_under_an_intent() {
    let g = Guard::new();
    open_intent(&g, "guard-evidence-create", EVIDENCE, None, &g.new);
    let before = g.branches();
    let mut cmd = g.command(&["update-ref", EVIDENCE, g.new.as_str()]);
    cmd.env(WUJI_OP_ENV, "guard-evidence-create");
    let refused = format!("{EVIDENCE} is an evidence record; it is never created, moved or deleted");
    g.no_move(&before, cmd.output().unwrap(), &refused);
    assert_eq!(g.f.git.read_ref(EVIDENCE).unwrap(), None);
}
