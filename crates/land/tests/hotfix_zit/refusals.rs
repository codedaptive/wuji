// codechi:test zit
use crate::fixture::{hotfix_rule, refs, Fixture, ACTOR};
use crate::plain_git::{commit, tree};
use crate::require_none::REQUIRE_NONE;
use gitio::PushRefusal;
use land::{publish_hotfix_recorded, CheckedPublish, HotfixJudged, HotfixOutcome, HotfixRefusal, HotfixRule};
use oplog::{open_intents, read_op_log, OpPhase};

macro_rules! refusal_case {
    ($name:ident, $case:expr) => {
        #[test]
        fn $name() { refusal($case); }
    };
}
refusal_case!(wrong_parent, 0);
refusal_case!(missing_names_in_rule_order, 1);
refusal_case!(missing_hotfix_rule, 2);
refusal_case!(missing_evidence_rule, 3);
refusal_case!(missing_hotfix_rule_when_main_is_hotfix, 4);
refusal_case!(missing_evidence_rule_when_main_is_hotfix, 5);

#[cfg(unix)]
#[test]
fn remote_hook_refuses_hotfix_push() {
    let fx = Fixture::new();
    let h = fx.hotfix();
    crate::fixture::record(&fx.git, "hotfix-proof", &h);
    fx.install_pre_receive("#!/bin/sh\nexit 1\n");
    assert_eq!(
        publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::PushRefused { refname: "refs/heads/main".into(), refusal: HotfixRefusal::Push(PushRefusal::Hook) },
    );
    assert_eq!(fx.remote_main(), fx.base);
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), fx.base);
    let records = read_op_log(&fx.common).unwrap().records;
    let push: Vec<_> = records.iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(push.iter().map(|r| r.phase).collect::<Vec<_>>(), vec![OpPhase::Intent, OpPhase::Failed]);
    assert_eq!(push[0].op_id, push[1].op_id);
    assert!(open_intents(&records).iter().all(|r| r.kind != "publish-push"));
    assert!(records.iter().all(|r| r.kind != "publish-hotfix"));
}

fn refusal(case: u8) {
    let fx = Fixture::new();
    let parent = fx.hotfix();
    let h = if case == 0 {
        commit(&fx.git, &tree(&fx.git, &[("a.txt", "other\n")]), std::slice::from_ref(&parent), "other\n")
    } else { parent.clone() };
    let rule = HotfixRule { names: vec!["second".into(), "first".into()] };
    let expected = match case {
        0 => CheckedPublish::Done(HotfixOutcome::NotOnOrigin {
            parents: vec![parent], origin: fx.base.clone(),
        }),
        1 => CheckedPublish::EvidenceMissing { commit: h.clone(), names: vec!["second".into(), "first".into()] },
        _ => CheckedPublish::NoRule,
    };
    let evidence = if case == 3 || case == 5 { None } else { Some(&REQUIRE_NONE) };
    let default_hotfix = hotfix_rule();
    let hotfix = if case == 2 || case == 4 { None } else if case == 1 { Some(&rule) } else { Some(&default_hotfix) };
    if case >= 4 {
        fx.set_ref("refs/heads/main", &h);
    }
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, evidence, hotfix, &h).unwrap(), HotfixJudged::Checked(expected));
    assert_eq!(fx.branch("main"), if case >= 4 { h } else { fx.base.clone() });
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.remote_main(), fx.base);
    assert_eq!(fx.landing(), None);
    let records = read_op_log(&fx.common).unwrap().records;
    assert!(records.iter().all(|r| r.kind != "publish-push"));
    if case >= 4 {
        assert!(records.is_empty());
    }
}
