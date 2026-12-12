use crate::fixture::{protected, refs, Fixture, CANDIDATE};
use land::{guard_decide_with_packs, read_guard_packs, GuardHook, GuardVerdict};
use oplog::OpPhase;
use testkit::{raw_git_output, RawGitOpts};

fn inputs(fx: &Fixture) -> Vec<(GuardHook, String)> {
    let text = std::fs::read_to_string(fx.common.join("hook-runs")).unwrap();
    text.split("== ").filter_map(|entry| {
        let (header, input) = entry.split_once('\n')?;
        if !input.lines().any(|line| line.split_whitespace().any(|word| word == CANDIDATE)) {
            return None;
        }
        let mut args = header.split_whitespace();
        let hook = match args.next()? {
            "reference-transaction" if args.next()? == "prepared" => GuardHook::ReferenceTransaction { state: "prepared".into() },
            "pre-push" => GuardHook::PrePush { remote: args.next()?.into(), url: args.next()?.into(), push_urls: None },
            _ => return None,
        };
        Some((hook, input.into()))
    }).collect()
}

#[test]
fn direct_moves_are_refused_and_promote_moves_are_allowed() {
    let fx = Fixture::new();
    fx.promote(&fx.c1).unwrap();
    std::fs::write(fx.common.join("hook-runs"), "").unwrap();
    std::fs::write(fx.common.join("refuse-hooks"), "").unwrap();
    let update = raw_git_output(&fx.repo.path, &["update-ref", CANDIDATE, fx.c2.as_str()], &RawGitOpts::default());
    assert!(!update.status.success());
    let push = raw_git_output(&fx.repo.path, &["push", "origin", &format!("{}:{CANDIDATE}", fx.c2)], &RawGitOpts::default());
    assert!(!push.status.success());
    assert_eq!(fx.local(), Some(fx.c1.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c1.clone()));
    let captured = inputs(&fx);
    assert_eq!(captured.len(), 2, "{captured:?}");
    for (hook, input) in captured {
        let why = match &hook {
            GuardHook::ReferenceTransaction { .. } => "only Wuji moves refs/heads/candidate",
            GuardHook::PrePush { .. } => "only Wuji pushes refs/heads/candidate to origin",
        };
        let packs = read_guard_packs(&fx.git, &hook, &input, &refs(), &protected()).unwrap();
        assert_eq!(guard_decide_with_packs(&hook, &input, &refs(), &protected(), None, None, None, &[], &packs), GuardVerdict::Refuse {
            why: why.into(), owner: "whoever publishes this repository".into(), next: "move it forward with `ccwuji promote candidate <commit>`".into(),
        });
    }
    std::fs::remove_file(fx.common.join("refuse-hooks")).unwrap();
    std::fs::write(fx.common.join("hook-runs"), "").unwrap();
    let before = fx.records().len();
    fx.promote(&fx.c2).unwrap();
    let records = fx.records();
    let captured = inputs(&fx);
    assert_eq!(captured.len(), 2, "{captured:?}");
    for (hook, input) in captured {
        let kind = match &hook { GuardHook::ReferenceTransaction { .. } => "promote", GuardHook::PrePush { .. } => "promote-push" };
        let record = records[before..].iter().find(|r| r.kind == kind && r.phase == OpPhase::Intent).unwrap();
        let packs = read_guard_packs(&fx.git, &hook, &input, &refs(), &protected()).unwrap();
        assert_eq!(guard_decide_with_packs(&hook, &input, &refs(), &protected(), Some(&record.moves), None, None, &[], &packs), GuardVerdict::Allow);
    }
}
